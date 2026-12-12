//! Invariants on the v4 algorithm catalogue (default feature set).

// These tests reference specific algorithms by name, so they need the full
// default feature set.
#![cfg(feature = "default")]

use std::collections::HashSet;

use hash_bench::metadata::metadata_report;
use hash_bench::provenance::crate_version;

#[test]
fn schema_version_is_v4() {
    assert_eq!(metadata_report().schema_version, 4);
}

#[test]
fn names_are_unique() {
    let report = metadata_report();
    let mut seen = HashSet::new();
    for a in &report.algorithms {
        assert!(seen.insert(&a.name), "duplicate algorithm name {}", a.name);
    }
}

/// Every backing crate must resolve to exactly one locked version, otherwise
/// reports could not record (and `verify` could not compare) its version.
#[test]
fn every_crate_has_one_locked_version() {
    for a in &metadata_report().algorithms {
        assert!(
            crate_version(&a.crate_name).is_some(),
            "{}: crate `{}` is missing from Cargo.lock or locked at several versions",
            a.name,
            a.crate_name
        );
    }
}

#[test]
fn dos_resistant_implies_keyed() {
    for a in &metadata_report().algorithms {
        assert!(
            !a.dos_resistant || a.keyed,
            "{} is dos_resistant but not keyed",
            a.name
        );
    }
}

#[test]
fn only_conditional_algorithms_lack_a_runner() {
    for a in hash_bench::registry() {
        if a.runner.is_none() {
            assert!(
                a.requires.is_some(),
                "{} has no runner and no requirement",
                a.name
            );
        }
    }
}

#[test]
fn known_keyed_tags_present() {
    let report = metadata_report();
    let get = |name: &str| {
        report
            .algorithms
            .iter()
            .find(|a| a.name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    for name in ["SipHash-1-3", "SipHash-2-4", "AHash", "HighwayHash-64"] {
        let a = get(name);
        assert!(
            a.keyed && a.dos_resistant,
            "{name} should be keyed + DoS-resistant"
        );
    }
    for name in ["XXH3_64", "XXH3_128", "foldhash"] {
        let a = get(name);
        assert!(
            a.keyed && !a.dos_resistant,
            "{name} should be keyed, not DoS-resistant"
        );
    }
}
