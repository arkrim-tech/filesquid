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

/// Extract the value of a `package = "..."` key on `line`, ignoring substrings
/// such as `../packages/...`.
fn renamed_package(line: &str) -> Option<&str> {
    let mut rest = line;
    for _ in 0..16 {
        let pos = rest.find("package")?;
        let before = &rest[..pos];
        let after = &rest[pos + "package".len()..];
        let key_boundary = before
            .chars()
            .next_back()
            .is_none_or(|ch| matches!(ch, '{' | ',' | ' ' | '\t'));
        if key_boundary && after.trim_start().starts_with('=') {
            return after.split('"').nth(1);
        }
        rest = after;
    }
    None
}

/// Extract `<dep>` from a sub-table dependency header such as
/// `[dependencies.tokio]` or `[target.'cfg(...)'.dependencies.filesquid-archive]`.
fn subtable_dep(header: &str, library_only: bool) -> Option<&str> {
    let inner = header.strip_prefix('[')?.strip_suffix(']')?;
    let prefixes = if library_only {
        &["dependencies.", "build-dependencies."][..]
    } else {
        &["dependencies.", "build-dependencies.", "dev-dependencies."][..]
    };
    for prefix in prefixes {
        if let Some(dep) = inner.strip_prefix(prefix) {
            return dep.split('.').next();
        }
        let target_marker = format!(".{prefix}");
        if inner.starts_with("target.") {
            if let Some((_, dep)) = inner.rsplit_once(&target_marker) {
                return dep.split('.').next();
            }
        }
    }
    None
}

/// Parse the normalised dependency name from a key-value line in a dependency table.
fn line_dep_name(line: &str) -> String {
    let key = line.split(['=', '.']).next().unwrap_or_default();
    normalize(renamed_package(line).unwrap_or(key))
}

/// Whether a manifest table header holds dependencies the library links
/// (dev-dependencies never reach the library).
pub fn is_library_table(header: &str) -> bool {
    header == "[dependencies]"
        || header == "[build-dependencies]"
        || (header.starts_with("[target.")
            && (header.ends_with(".dependencies]") || header.ends_with(".build-dependencies]")))
}

/// Package names of the dependencies the library links, renames resolved.
pub fn dependency_names(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    let mut subtable: Option<String> = None;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            if let Some(dep) = subtable.take() {
                names.push(normalize(&dep));
            }
            inside = is_library_table(line);
            subtable = subtable_dep(line, true).map(str::to_string);
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(dep) = subtable.as_mut() {
            if let Some(renamed) = renamed_package(line) {
                *dep = renamed.to_string();
            }
        } else if inside {
            names.push(line_dep_name(line));
        }
    }
    if let Some(dep) = subtable {
        names.push(normalize(&dep));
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
/// `None` when it does not. Renames (`package = "..."`) and sub-table headers
/// (`[dependencies.foo]`) are resolved.
pub fn table_naming(manifest: &str, package: &str) -> Option<String> {
    let mut table = String::new();
    let mut subtable: Option<(String, String)> = None;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            if let Some((hdr, dep)) = subtable.take() {
                if normalize(&dep) == package {
                    return Some(hdr);
                }
            }
            table = line.to_string();
            subtable = subtable_dep(line, false).map(|d| (line.to_string(), d.to_string()));
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((_, dep)) = subtable.as_mut() {
            if let Some(renamed) = renamed_package(line) {
                *dep = renamed.to_string();
            }
        } else if table.contains("dependencies") && line_dep_name(line) == package {
            return Some(table);
        }
    }
    subtable
        .filter(|(_, dep)| normalize(dep) == package)
        .map(|(hdr, _)| hdr)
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
