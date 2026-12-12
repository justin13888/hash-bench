# hash-bench

This benchmark compares the runtime performance of hashing algorithms in Rust, on desktops and on phones. It was originally created to choose a hash for the [Beam](https://github.com/justin13888/beam) project, and later extended to Android and iOS to evaluate hardware-accelerated hashing for [Capsule](https://github.com/Capsulsaurus/Capsule).

> Notes:
> - Each algorithm is measured with **one implementation**: the fastest well-maintained Rust crate we found (see [Implementation choices](#implementation-choices)). Results are therefore bounded by that crate's quality.
> - Not sure which algorithm to reach for? See [Choosing an algorithm](#choosing-an-algorithm).

## Testing Methodology

The benchmark measures the time taken to hash input data preloaded into heap memory, across:

- **Input size**: 64 B, 256 B, 1 KiB, 10 MiB and 100 MiB by default.
- **Thread count**: 1, physical cores and logical cores (deduplicated).

Each cell is auto-calibrated so a timed batch spans at least 0.5 ms, then warmed up. Samples are taken **round-robin**: within each (size, threads) group, every algorithm contributes one timed batch per round, for 30 rounds. Slow drift in the machine's state (thermal throttling, above all on phones) then hits every algorithm in the group equally, so rankings within a group stay fair even when absolute speed drifts. The report records the mean, median, standard deviation and a 95% confidence interval. For an ordinary algorithm, the thread axis is the number of independent hashes run concurrently. For an internally parallel one (BLAKE3 in `rayon` mode), it's the size of the pool hashing a single stream, so the two are directly comparable. Parallel work runs on [rayon](https://github.com/rayon-rs/rayon) pools. See [`src/bench/`](src/bench/) for details.

**Hardware acceleration** is recorded rather than toggled. For every run and algorithm, the report lists the dedicated ISA extensions the implementation used on that device (SHA-NI, ARMv8 SHA1/SHA2/SHA512/SHA3, AES, PCLMULQDQ/PMULL, CRC32 instructions). Generic SIMD (SSE/AVX/NEON) isn't listed: nearly every fast hash vectorises.

### Algorithms

59 hashing algorithms are benchmarked across two categories. ⚠️ marks a crate flag (see [Implementation choices](#implementation-choices)); flags are about the Rust crate, not the algorithm.

#### Cryptographic (37)

| Algorithm | Crate | Output (bits) | HW extensions used when present | Notes |
|---|---|---|---|---|
| BLAKE3 | [`blake3`](https://crates.io/crates/blake3) | 256 | — | Single-stream |
| BLAKE3 (rayon) | [`blake3`](https://crates.io/crates/blake3) | 256 | — | Multi-threaded single stream via `update_rayon` |
| BLAKE2b512 / BLAKE2b256 / BLAKE2s256 | [`blake2`](https://crates.io/crates/blake2) | 512 / 256 / 256 | — | RFC 7693; WireGuard, Argon2 |
| SHA-1 | [`sha1`](https://crates.io/crates/sha1) | 160 | SHA-NI, ARMv8 SHA1 | Broken — reference only |
| SHA-224 | [`sha2`](https://crates.io/crates/sha2) | 224 | SHA-NI, ARMv8 SHA2 | NIST FIPS 180-4 |
| SHA-256 | [`ring`](https://crates.io/crates/ring) | 256 | SHA-NI, ARMv8 SHA2 | NIST FIPS 180-4; Bitcoin, TLS |
| SHA-384 / SHA-512 / SHA-512/224 / SHA-512/256 | [`sha2`](https://crates.io/crates/sha2) | 384 / 512 / 224 / 256 | ARMv8.2 SHA512 | NIST FIPS 180-4 |
| SHA3-224 / 256 / 384 / 512 | [`sha3`](https://crates.io/crates/sha3) | 224–512 | ARMv8.2 SHA3 | NIST FIPS 202 |
| SHAKE128 / SHAKE256 | [`shake`](https://crates.io/crates/shake) | XOF (benched at 256 / 512) | ARMv8.2 SHA3 | NIST FIPS 202 |
| Keccak-224 / 256 / 384 / 512 | [`sha3`](https://crates.io/crates/sha3) | 224–512 | ARMv8.2 SHA3 | Pre-NIST Keccak; Keccak-256 used by Ethereum |
| KangarooTwelve | [`k12`](https://crates.io/crates/k12) | XOF (benched at 256) | ARMv8.2 SHA3 | RFC 9861 (KT128) |
| MD5 | [`md-5`](https://crates.io/crates/md-5) | 128 | — | Broken — reference only |
| RIPEMD-128 / 160 / 256 / 320 | [`ripemd`](https://crates.io/crates/ripemd) | 128–320 | — | ISO/IEC 10118-3; RIPEMD-160 used by Bitcoin |
| SM3 | [`sm3`](https://crates.io/crates/sm3) | 256 | — | GB/T 32905-2016 |
| Streebog-256 / 512 | [`streebog`](https://crates.io/crates/streebog) | 256 / 512 | — | GOST R 34.11-2012 |
| Kupyna-224 / 256 / 384 / 512 | [`kupyna`](https://crates.io/crates/kupyna) | 224–512 | — | DSTU 7564:2014 |
| Whirlpool | [`whirlpool`](https://crates.io/crates/whirlpool) | 512 | — | ISO/IEC 10118-3; VeraCrypt |
| Ascon-Hash256 | [`ascon-hash`](https://crates.io/crates/ascon-hash) ⚠️ low-adoption | 256 | — | NIST SP 800-232 lightweight standard |

#### Non-cryptographic (22)

| Algorithm | Crate | Output (bits) | HW extensions used when present | Notes |
|---|---|---|---|---|
| CRC32 | [`crc-fast`](https://crates.io/crates/crc-fast) | 32 | PCLMULQDQ/VPCLMULQDQ, ARMv8 CRC, PMULL, EOR3 | IEEE; zlib/gzip, PNG |
| CRC32C | [`crc-fast`](https://crates.io/crates/crc-fast) | 32 | SSE4.2 CRC32, PCLMULQDQ/VPCLMULQDQ, ARMv8 CRC, PMULL, EOR3 | Castagnoli; iSCSI, Btrfs, LevelDB, gRPC |
| CRC64 | [`crc-fast`](https://crates.io/crates/crc-fast) | 64 | PCLMULQDQ/VPCLMULQDQ, PMULL, EOR3 | CRC-64/XZ; xz |
| XXH32 / XXH64 | [`xxhash-rust`](https://crates.io/crates/xxhash-rust) | 32 / 64 | — | |
| XXH3_64 / XXH3_128 | [`xxhash-rust`](https://crates.io/crates/xxhash-rust) | 64 / 128 | — | Linux kernel, rsync |
| SipHash-1-3 / SipHash-2-4 | [`siphasher`](https://crates.io/crates/siphasher) | 64 | — | Python `dict`; Rust `HashMap` default |
| AHash | [`ahash`](https://crates.io/crates/ahash) | 64 | AES-NI (compile-time, x86 only) | Portable fallback on aarch64 with stable Rust |
| foldhash | [`foldhash`](https://crates.io/crates/foldhash) | 64 | — | `hashbrown` default since 0.15 |
| rapidhash | [`rapidhash`](https://crates.io/crates/rapidhash) | 64 | — | v3; official wyhash successor |
| gxhash | [`gxhash`](https://crates.io/crates/gxhash) | 64 | AES (compile-time, required) | Skipped on targets without AES + SSE2/NEON |
| wyhash | [`wyhash-final4`](https://crates.io/crates/wyhash-final4) ⚠️ stale, low-adoption | 64 | — | final4 revision; Go runtime, Zig |
| FxHash | [`rustc-hash`](https://crates.io/crates/rustc-hash) | 64 | — | `rustc` (rustc-hash v2 algorithm) |
| FarmHash | [`farmhash`](https://crates.io/crates/farmhash) ⚠️ stale | 64 | — | Google; TensorFlow |
| MurmurHash3 | [`fastmurmur3`](https://crates.io/crates/fastmurmur3) ⚠️ stale, low-adoption | 128 | — | x64_128; Cassandra, Elasticsearch |
| HighwayHash-64 / 128 / 256 | [`highway`](https://crates.io/crates/highway) | 64 / 128 / 256 | — | Google; keyed |
| FNV-1a | [`fnv`](https://crates.io/crates/fnv) ⚠️ stale | 64 | — | Go `hash/fnv`; crate is feature-complete |
| Adler32 | [`simd-adler32`](https://crates.io/crates/simd-adler32) | 32 | — | zlib checksum — reference only |

**Inclusion criteria:** each algorithm family is included only if it's (1) formally standardized (NIST, ISO, RFC, national standard) or (2) used in at least one significant production system or tool. When a family is included, all of its standard output sizes are benchmarked.

### Implementation choices

Where several crates implement the same algorithm, we benchmarked them side by side and kept the fastest. When two were within about 5% of each other, we kept the better-maintained crate. Candidates had to produce bit-identical output before they were timed. The bake-off ran single-threaded at 64 B / 1 KiB / 1 MiB on two devices in 2026-12: an Apple M3 Pro, and a Snapdragon 8 Elite Gen 5 (SM8850) phone. Figures are GB/s at **1 MiB**, given as M3 Pro / SM8850.

| Algorithm | Kept | Rejected |
|---|---|---|
| SHA-256 | `ring`: 2.48 / 2.40 | `sha2` 2.13 / 2.16 (`sha2` still provides SHA-224 and the SHA-512 family: `ring` lacks SHA-224, and the SHA-512 family was within noise) |
| SHA-1 | `sha1` 0.11: 2.54 / 2.29 | previous hand-rolled intrinsics 2.33 / 2.15 (now redundant, since `sha1` 0.11 auto-detects SHA-NI / ARMv8 SHA1); `ring` 0.65 / 0.54 |
| CRC32 | `crc-fast`: 90.4 / 79.5 | `crc32fast` 80.0 / 49.8 (10–20% faster at ≤1 KiB, much slower in bulk) |
| CRC32C | `crc-fast`: 98.7 / 79.5 | `crc32c` 25.2 / 10.6 |
| CRC64 (XZ) | `crc-fast`: 59.9 / 56.3 | `crc64fast` 63.3 / 42.9 (stale since 2024) |
| XXH3 / XXH64 / XXH32 | `xxhash-rust`: XXH3_64 34.8 / 35.4 | `twox-hash` 2.x 40.3 / 36.7 (mixed: 4–15% faster in bulk, 2–3% slower at 64 B and 1 KiB) |
| MurmurHash3 | `fastmurmur3`: 6.75 / 6.21 | `murmur3` 4.07 / 3.53 |
| Adler32 | `simd-adler32`: 37.7 / 33.5 | `adler2` 6.40 / 5.58 (`adler` is deprecated) |
| wyhash | `wyhash-final4`: 29.8 / 24.8 | `wyhash`'s final3 27.2 / 25.5 (mixed; we kept final4, the current upstream revision). Note that `wyhash::wyhash`, which this benchmark previously measured, is the obsolete **v1** algorithm |
| AHash, FarmHash, FxHash, foldhash, rapidhash, gxhash, HighwayHash | — | no credible alternative Rust implementation |

**Crate flags** (snapshot 2026-12-11, from crates.io and GitHub):
- *stale*: no release in the previous 24 months.
- *low-adoption*: fewer than ~500k downloads in the last 90 days **and** fewer than 100 GitHub stars.

## Results

**Live interactive results:** [hash.justinchung.net](https://hash.justinchung.net)

Raw data lives in [`results/`](results/): one `results/<machine-id>/results.json` per device, conforming to [`schema/results.v4.schema.json`](schema/results.v4.schema.json). The dashboard shows one device at a time. Cross-device comparison is a separate, explicit view.

### Provenance and comparability

Every report says exactly what produced it:

- **`build`**:
  - `git_commit`, and `git_dirty`, which covers uncommitted changes to build inputs: `src/`, `Cargo.*`, `build.rs`, `rust-toolchain.toml`, `mobile/`;
  - `rustc` version;
  - target triple and profile;
  - effective RUSTFLAGS;
  - the target features compiled in.

  All of this is captured at compile time by [`build.rs`](build.rs).
- **`algorithms`**: for each algorithm, the crate and its exact locked version, plus the HW extensions used on the device.
- **`methodology_version`**: bumped whenever a change alters what a number means. That includes the harness, input generation, how threads are applied, or how throughput is derived.

`hash-bench run` **refuses to run** from a dirty tree, an unknown commit or a non-release build. `--allow-dirty` exists for throwaway runs, but `verify` rejects their output.

`hash-bench verify`, which runs in CI on every PR and gates deployment, is **strict**. A result only passes if:
1. it was built clean, in release mode, from a commit that is an ancestor of `HEAD`;
2. its `methodology_version`, `rustc`, and **every algorithm's crate and crate version** match the current checkout;
3. it covers every algorithm in the catalogue, at every size and thread count it declares, exactly once. The only exception is algorithms with a compile-time requirement, such as gxhash, which may be listed as skipped with a reason.

A dependency bump, toolchain bump or methodology change therefore makes existing results **stale**, and those machines have to be re-run (or their results removed) in the same PR. That's deliberate: the dashboard never compares numbers produced by different library versions. Verification is host-independent, so x86 CI can verify an iPhone result.

## Choosing an algorithm

A faster hash is only useful if it's the right *kind* of hash. In practice, the choice is less about raw throughput than about whether you need cryptographic guarantees. Separately, it's about whether you need a *standardized* algorithm:

- **Cryptographic + security-sensitive:** prefer a NIST-standardized (SHA-2 / SHA-3) hash. Both are hardware-accelerated on modern CPUs and fast enough for almost all workloads. Standardization also tends to matter for audits, compliance and interop. BLAKE3 is faster still and shines when you can use its internal multi-threading on large inputs, but single-stream SHA-2/SHA-3 is usually sufficient and avoids the standardization question.
- **Non-cryptographic (hash maps, checksums, dedup, sharding):** the XXH3 family (XXH3_64 / XXH3_128) is an excellent default with essentially no downside. The exceptions are strict latency constraints on tiny keys, or a need to match an existing on-disk or wire format.

This is general engineering guidance, not a conclusion drawn from these benchmarks — see [Limitations](#limitations).

## Project layout

`hash-bench` is a Rust **library** plus a standalone benchmark **binary**:

- Each algorithm family lives in its own module under [`src/algorithms/`](src/algorithms/), carrying its own metadata, behind its own Cargo feature. [`src/registry.rs`](src/registry.rs) defines the metadata types and `src/lib.rs` aggregates whichever families are enabled. The catalogue is target-independent.
- Every hash crate is an optional dependency. A slim build selects only the families it needs, e.g. `cargo build --no-default-features --features sha2,blake3`.
- The CLI lives in [`src/cli.rs`](src/cli.rs). It's used by the desktop binary and, through [`mobile/ios/ffi`](mobile/ios/ffi), by the iOS runner app.
- Algorithm metadata is the single source of truth: `hash-bench metadata` emits [`web/src/data/algorithms.json`](web/src/data/algorithms.json), which the dashboard consumes.
- [`tests/kat.rs`](tests/kat.rs) checks every algorithm against published test vectors where they exist, and against a golden snapshot ([`tests/golden.json`](tests/golden.json)) so that a crate upgrade or swap can't silently change an algorithm.

## Running the benchmark

### Prerequisites

- Rust via [rustup](https://rustup.rs/). The toolchain and mobile targets are pinned in [`rust-toolchain.toml`](rust-toolchain.toml).
- [mise](https://mise.jdx.dev/), which installs the pinned dev tools (hk, Bun, cargo-ndk, XcodeGen) and runs project tasks. Run `mise install` once after cloning.

### Commands

```bash
mise tasks                                   # List available tasks
mise run bench <machine-id>                  # Benchmark this machine (target-cpu=native)
mise run bench-android <machine-id>          # Benchmark an Android device over USB
mise run bench-ios <machine-id> "<SoC>"      # Benchmark an iPhone/iPad over USB
mise run bench-filter <machine-id> "BLAKE3"  # Exploratory filtered run (not committable)
mise run verify                              # Verify all results (as CI does)
mise run test                                # Unit + known-answer + golden tests
mise run gen-metadata                        # Regenerate web/src/data/algorithms.json
mise run dev                                 # Start the web dashboard dev server
mise run check-all                           # fmt, clippy, web lint + typecheck
```

The binary can also be run directly for finer control (`cargo run --release -- run --help`):

```bash
cargo run --release -- run --machine-id my-machine \
  --sizes 64,1024,1048576 --concurrency 1,8 --sample-count 30 --warmup 3000
```

### Mobile (Android and iOS, driven from a Mac over USB)

Both drivers cross-compile a **release** build, install it, run the full benchmark on the device while streaming progress to your terminal, and copy the report into `results/<machine-id>/results.json`. They then run `verify` on it. No app has to be opened by hand and no data has to be sent back manually.

**Android** ([`mobile/android/bench.sh`](mobile/android/bench.sh)): needs the Android SDK platform-tools (`adb`), an NDK (auto-detected under `$ANDROID_HOME/ndk`, or set `ANDROID_NDK_HOME`), USB debugging enabled, and the phone plugged in. The script:
- maps the device's CPU features (`/proc/cpuinfo`) to Rust target features, the cross-compile equivalent of `target-cpu=native`;
- pushes a plain CLI binary to `/data/local/tmp`;
- keeps the screen awake for the duration of the run (and aborts if it sleeps): Android vendors cap CPU clocks while the display is off;
- records the device model, SoC and Android version.

Set `ANDROID_SERIAL` if several devices are attached.

```bash
mise run bench-android pixel-9-pro
```

**iOS** ([`mobile/ios/`](mobile/ios/)): iOS can't run a bare binary, so a minimal SwiftUI app links the Rust CLI as a static library and forwards its launch arguments to it. Requirements:
- Xcode, and an Apple development team ID for automatic signing (`HASH_BENCH_TEAM_ID`);
- the device trusting this Mac, with Developer Mode on;
- the device unlocked, with the app in the foreground for the whole run. The app disables auto-lock.

The SoC name must be passed explicitly because iOS doesn't expose it.

```bash
HASH_BENCH_TEAM_ID=ABCDE12345 mise run bench-ios iphone-17-pro-max "Apple A19 Pro"
```

### Contributing results

1. Start from a commit that's on `master` (or in your PR), with no uncommitted changes to build inputs. The run refuses to start from a dirty tree.
2. Run `mise run bench <id>` (desktop), `mise run bench-android <id>` or `mise run bench-ios <id> "<SoC>"`.
3. Open a PR with `results/<id>/results.json`. CI runs `verify`, which checks provenance, comparability with `HEAD` and completeness. The dashboard redeploys when the PR is merged.

If your PR changes dependencies, the toolchain or methodology, `verify` will flag every existing result as stale. Re-run those machines or remove their results in the same PR.

## Development

### Git Hooks (hk)

This project uses [hk](https://hk.jdx.dev/) for Git hooks, configured in [`hk.pkl`](hk.pkl). After `mise install`, install the hooks once with `hk install --mise`.
- **pre-commit**: runs `cargo fmt`, then `cargo clippy --fix` followed by `cargo clippy -D warnings`. It aborts the commit if the auto-fixes modified any files.
- **pre-push**: also runs the test suite.

### CI

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on every PR and push to `master`:
- **Rust**:
  - fmt;
  - clippy (all features and no features);
  - feature subsets;
  - tests;
  - the `algorithms.json` sync check;
  - `verify` on all results.
- **Android / iOS**: release cross-builds, including the unsigned iOS runner app.
- **Web**: Biome, typecheck, and a build that validates every result against the JSON Schemas.
- **Deploy** (on `master` only): publishes the dashboard to Cloudflare Pages, and only if Rust and Web both pass.

## Limitations

- **Per-device results**: numbers reflect the specific hardware and its thermal state. Phones throttle during long runs. On a Snapdragon 8 Elite Gen 5, compute-bound hashes ran 1.3–1.7× faster on a cool phone than late in a full run. Round-robin sampling keeps algorithms comparable *within* a (size, threads) group. Comparisons *across* sizes or thread counts on a phone, and absolute phone numbers, reflect sustained (warm) performance rather than peak. Compare devices only through the dedicated comparison view.
- **Noisy cells**: tiny inputs hashed on every core are dominated by thread wake-up jitter, especially on Android. Cells whose 95% CI spans more than 25% of the median are marked ⚠ in the dashboard.
- **Throughput only**: the benchmark measures raw hashing throughput on preloaded heap memory. It doesn't capture memory allocation overhead or streaming use cases.
- **Rust implementations**: results depend on the quality of each crate's implementation; faster C/C++ or assembly implementations may exist. HW feature labels come from reading each crate's dispatch code combined with runtime CPU detection. They are not an instruction trace.
- **Scheduling**: no core pinning. On big.LITTLE / P+E-core systems, the OS decides placement.
- **No collision/security testing**: this benchmark is purely about performance.

## Contributions

Open to PRs for additional hashing algorithms or benchmark results from new hardware.

## License

This repository is licensed under the MIT license.
