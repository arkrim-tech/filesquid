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

/// Whether a trimmed source line declares a module (including visibility qualifiers).
fn is_mod_declaration(trimmed: &str) -> bool {
    if trimmed.starts_with("//") {
        return false;
    }
    trimmed.starts_with("mod ") || (trimmed.starts_with("pub") && trimmed.contains(" mod "))
}

#[test]
fn the_crate_declares_no_module_beyond_the_eight() {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("lib.rs");
    let mod_lines: Vec<&str> = lib
        .lines()
        .map(str::trim)
        .filter(|line| is_mod_declaration(line))
        .collect();
    let declared: Vec<&str> = mod_lines
        .iter()
        .filter_map(|line| line.strip_prefix("pub mod "))
        .map(|rest| rest.trim_end_matches(';'))
        .collect();
    assert_eq!(
        declared.len(),
        mod_lines.len(),
        "unexpected non-pub or qualified mod declaration: {mod_lines:?}"
    );
    // rustfmt orders the declarations by name, so compare as sorted lists.
    let mut expected = EXPECTED.to_vec();
    expected.sort_unstable();
    let mut sorted = declared.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, expected);
}

#[test]
fn missing_documentation_and_unsafe_code_are_compile_errors() {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("lib.rs");
    assert!(lib
        .lines()
        .any(|line| line.trim() == "#![deny(missing_docs)]"));
    assert!(lib
        .lines()
        .any(|line| line.trim() == "#![forbid(unsafe_code)]"));
}
