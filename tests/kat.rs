//! Known-answer tests for every algorithm, run through the registry's own
//! `digest` function (generated from the same expression as the benchmark
//! runner by the `hash!` macro).
//!
//! 1. **Published vectors** for algorithms with well-known test values.
//! 2. **Golden snapshot** (`tests/golden.json`) for *every* algorithm, so a
//!    crate swap or upgrade that silently changes the algorithm (e.g. wyhash
//!    v1 → final3) fails loudly. Regenerate deliberately with
//!    `UPDATE_GOLDEN=1 cargo test --test kat`.
//! 3. BLAKE3's rayon variant must agree with the single-stream hash.

// These tests reference specific algorithms by name, so they need the full
// default feature set.
#![cfg(feature = "default")]

use std::collections::BTreeMap;

use hash_bench::registry;

fn digest(name: &str, data: &[u8]) -> Option<String> {
    let a = registry().into_iter().find(|a| a.name == name)?;
    a.runner?;
    Some(hex::encode((a.digest)(data)))
}

const CHECK: &[u8] = b"123456789";

#[test]
fn published_vectors() {
    #[rustfmt::skip]
    let vectors: &[(&str, &[u8], &str)] = &[
        ("MD5", b"abc", "900150983cd24fb0d6963f7d28e17f72"),
        ("SHA-1", b"abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
        ("SHA-256", b"abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ("SHA-512", b"abc", "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"),
        ("SHA3-256", b"abc", "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"),
        ("Keccak-256", b"", "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"),
        ("SHAKE128", b"", "7f9c2ba4e88f827d616045507605853ed73b8093f6efbc88eb1a6eacfa66ef26"),
        ("KangarooTwelve", b"", "1ac2d450fc3b4205d19da7bfca1b37513c0803577ac7167f06fe2ce1f0ef39e5"),
        ("BLAKE2b512", b"abc", "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"),
        ("BLAKE3", b"", "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"),
        ("RIPEMD-160", b"abc", "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"),
        ("SM3", b"abc", "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"),
        ("CRC32", CHECK, "cbf43926"),
        ("CRC32C", CHECK, "e3069283"),
        ("CRC64", CHECK, "995dc9bbdf1939fa"),
        ("Adler32", b"Wikipedia", "11e60398"),
        ("XXH32", b"", "02cc5d05"),
        ("XXH64", b"", "ef46db3751d8e999"),
        ("XXH3_64", b"", "2d06800538d394c2"),
    ];
    let mut failures = Vec::new();
    for (name, input, want) in vectors {
        match digest(name, input) {
            Some(got) if got == *want => {}
            Some(got) => failures.push(format!("{name}({input:?}): got {got}, want {want}")),
            None => failures.push(format!("{name}: not in registry")),
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Inputs for the golden snapshot: empty, short, and multi-block.
fn golden_inputs() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("empty", Vec::new()),
        ("abc", b"abc".to_vec()),
        ("4099B", (0..4099u32).map(|i| (i % 251) as u8).collect()),
    ]
}

/// Algorithms whose *output* (not just speed) depends on a compile-time HW
/// path. Their golden key includes the features used, e.g.
/// `AHash[aes-ni]`; a missing key for such a variant is skipped, not failed,
/// since it can only be generated on matching hardware.
const HW_DEPENDENT_OUTPUT: &[&str] = &["AHash"];

#[test]
fn golden_snapshot() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden.json");
    let mut golden: BTreeMap<String, BTreeMap<String, String>> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|_| "{}".into()))
            .expect("tests/golden.json is not valid JSON");
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();

    let mut failures = Vec::new();
    for a in registry() {
        if a.runner.is_none() {
            continue; // not compiled for this target
        }
        let hw_dependent = HW_DEPENDENT_OUTPUT.contains(&a.name);
        let used = a.hw_features_used();
        let key = if hw_dependent && !used.is_empty() {
            format!("{}[{}]", a.name, used.join(","))
        } else {
            a.name.to_string()
        };
        if hw_dependent && !update && !golden.contains_key(&key) {
            eprintln!("note: no golden values for {key} on this build; skipping");
            continue;
        }
        for (label, input) in golden_inputs() {
            let got = hex::encode((a.digest)(&input));
            let entry = golden.entry(key.clone()).or_default();
            match entry.get(label) {
                Some(want) if *want == got => {}
                _ if update => {
                    entry.insert(label.to_string(), got);
                }
                Some(want) => failures.push(format!("{key} [{label}]: got {got}, want {want}")),
                None => failures.push(format!("{key} [{label}]: no golden value")),
            }
        }
    }
    if update {
        let json = serde_json::to_string_pretty(&golden).unwrap();
        std::fs::write(path, json + "\n").unwrap();
    }
    assert!(
        failures.is_empty(),
        "digest changed — if intentional, run `UPDATE_GOLDEN=1 cargo test --test kat`:\n{}",
        failures.join("\n")
    );
}

#[test]
fn blake3_rayon_matches_single_stream() {
    let data: Vec<u8> = (0..(1u32 << 20)).map(|i| (i % 251) as u8).collect();
    let single = blake3::hash(&data);
    let mut h = blake3::Hasher::new();
    h.update_rayon(&data);
    assert_eq!(h.finalize(), single);
}
