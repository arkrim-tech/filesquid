//! Manifest and source scans shared by the isolation unit tests and the
//! Cucumber harness (AR-S-002 to AR-S-005). Pure text checks, apart from
//! `source_files`, which walks a directory.

use std::fs;
use std::path::{Path, PathBuf};

/// The only FileSquid crate the archive layer may depend on (C-060).
pub const ALLOWED_FILESQUID: &[&str] = &["filesquid-ocfl"];

/// Crates the archive layer MUST NOT depend on: HTTP servers and clients,
/// async network runtimes, desktop shells, databases, the Automerge sync, SSH
/// protocol libraries, and cryptography crates (OpenSSL arrives behind the
/// `crypto` module with Task AN-1.2; until then no cryptography crate at all).
pub const FORBIDDEN: &[&str] = &[
    "axum",
    "hyper",
    "reqwest",
    "tokio",
    "tauri",
    "rusqlite",
    "sqlx",
    "automerge",
    "openssl",
    "openssl-sys",
    "ring",
    "ed25519-dalek",
    "ml-dsa",
    "slh-dsa",
    "ssh2",
    "russh",
];

/// Source fragments that would open a listening socket or speak a network
/// protocol in process (AR-S-005: no daemon, no listener; OpenSSH is run, not linked).
pub const SOCKET_MARKERS: &[&str] = &[
    "TcpListener",
    "UdpSocket",
    "UnixListener",
    "std::net",
    ".bind(",
    ".listen(",
    ".accept(",
];

/// Most directories the source scan walks (AGENTS.md section 22).
pub const MAX_SOURCE_DIRS: usize = 64;

/// The crate directory.
pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A package name in one spelling: lower case, `_` read as `-`.
pub fn normalize(name: &str) -> String {
    name.trim()
        .trim_matches('"')
        .to_ascii_lowercase()
        .replace('_', "-")
}

/// Whether a manifest table header holds dependencies the library links
/// (dev-dependencies never reach the library).
pub fn is_library_table(header: &str) -> bool {
    header == "[dependencies]"
        || header == "[build-dependencies]"
        || (header.starts_with("[target.") && header.ends_with(".dependencies]"))
}

/// Package names of the dependencies the library links, renames resolved.
pub fn dependency_names(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = is_library_table(line);
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let key = line.split('=').next().unwrap_or_default();
        let renamed = line
            .split("package")
            .nth(1)
            .and_then(|rest| rest.split('"').nth(1));
        names.push(normalize(renamed.unwrap_or(key)));
    }
    names
}

/// Reasons `manifest` breaks the dependency rules; empty when it keeps them.
pub fn manifest_problems(manifest: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for name in dependency_names(manifest) {
        if name.starts_with("filesquid") && !ALLOWED_FILESQUID.contains(&name.as_str()) {
            problems.push(format!("{name}: not an allowed FileSquid dependency"));
        }
        if FORBIDDEN.contains(&name.as_str()) {
            problems.push(format!("{name}: forbidden dependency"));
        }
    }
    if manifest.lines().any(|line| line.trim() == "[[bin]]") {
        problems.push("the crate declares a binary; `fsquid` is the only one".to_string());
    }
    problems
}

/// Socket markers found in `source`, comment lines skipped.
pub fn socket_markers(source: &str) -> Vec<&'static str> {
    let code: Vec<&str> = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    SOCKET_MARKERS
        .iter()
        .copied()
        .filter(|marker| code.iter().any(|line| line.contains(marker)))
        .collect()
}

/// Every `.rs` file under `dir`, walking at most `MAX_SOURCE_DIRS` directories.
pub fn source_files(dir: &Path) -> Vec<PathBuf> {
    let mut pending = vec![dir.to_path_buf()];
    let mut files = Vec::new();
    for _ in 0..MAX_SOURCE_DIRS {
        let Some(next) = pending.pop() else {
            return files;
        };
        for entry in fs::read_dir(&next).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    assert!(pending.is_empty(), "raise MAX_SOURCE_DIRS after review");
    files
}

/// The target table `filesquid-cli` must use for the archive layer (AR-S-002).
pub const NATIVE_TABLE: &str =
    "[target.'cfg(any(target_os = \"linux\", target_os = \"macos\"))'.dependencies]";

/// The manifest table header under which `manifest` names `package`, or
/// `None` when it does not. Renames (`package = "..."`) are resolved.
pub fn table_naming(manifest: &str, package: &str) -> Option<String> {
    let mut table = String::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            table = line.to_string();
            continue;
        }
        if !table.contains("dependencies") || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let key = line.split('=').next().unwrap_or_default();
        let renamed = line
            .split("package")
            .nth(1)
            .and_then(|rest| rest.split('"').nth(1));
        if normalize(renamed.unwrap_or(key)) == package {
            return Some(table);
        }
    }
    None
}

/// Reasons a workspace breaks AR-S-002, from `(crate name, manifest text)`
/// pairs: a crate other than `filesquid-cli` names `filesquid-archive`, or
/// `filesquid-cli` names it outside [`NATIVE_TABLE`]. The full check, with
/// edges through other crates, is `scripts/lib/archive_isolation.py`.
pub fn dependent_problems(manifests: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, manifest) in manifests {
        let Some(table) = table_naming(manifest, "filesquid-archive") else {
            continue;
        };
        if name != "filesquid-cli" {
            problems.push(format!("{name} depends on filesquid-archive in {table}"));
        } else if table != NATIVE_TABLE {
            problems.push(format!("{name} names filesquid-archive in {table}"));
        }
    }
    problems
}
