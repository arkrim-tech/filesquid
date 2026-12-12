//! AR-S-001: the archive layer is one crate with eight documented modules.

use std::fs;
use std::path::PathBuf;

use filesquid_archive::MODULES;

/// The module names ADR 043 Decision 4 fixes.
const EXPECTED: [&str; 8] = [
    "deposit",
    "holdings",
    "replicate",
    "audit",
    "restore",
    "sync",
    "crypto",
    "hooks",
];

/// The crate's `src/` directory.
fn src() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn the_crate_names_its_eight_modules() {
    assert_eq!(MODULES, EXPECTED);
}

#[test]
fn every_module_is_public_and_reachable() {
    // Compile-time proof: each path resolves to a public module. The modules
    // are empty until their tasks build them, so nothing in them can be named.
    #[allow(unused_imports)]
    use filesquid_archive::{audit, crypto, deposit, holdings, hooks, replicate, restore, sync};
}

#[test]
fn every_module_file_starts_with_module_documentation() {
    for name in EXPECTED {
        let path = src().join(format!("{name}.rs"));
        let text = fs::read_to_string(&path).unwrap_or_else(|err| panic!("{name}.rs: {err}"));
        assert!(text.starts_with("//! "), "{name}.rs has no module docs");
    }
}

#[test]
fn the_crate_declares_no_module_beyond_the_eight() {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("lib.rs");
    let declared: Vec<&str> = lib
        .lines()
        .filter_map(|line| line.strip_prefix("pub mod "))
        .map(|rest| rest.trim_end_matches(';'))
        .collect();
    // rustfmt orders the declarations by name, so compare as sorted lists.
    let mut expected = EXPECTED.to_vec();
    expected.sort_unstable();
    let mut sorted = declared.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, expected);
    assert!(!lib.lines().any(|line| line.starts_with("mod ")));
}

#[test]
fn missing_documentation_and_unsafe_code_are_compile_errors() {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("lib.rs");
    assert!(lib.contains("#![deny(missing_docs)]"));
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}
