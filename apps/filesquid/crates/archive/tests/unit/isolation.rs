//! AR-S-003, AR-S-004 and AR-S-005: what the archive layer may depend on and
//! what its source may never do. Each check also runs on a synthetic input,
//! so a violation is proven to fail.
//!
//! Which crates may depend on this one (AR-S-002) is checked across the whole
//! workspace by `scripts/verify_archive_isolation.sh`.

use std::fs;

#[path = "../support/scan.rs"]
#[allow(dead_code)]
mod scan;

use scan::*;

#[test]
fn the_manifest_keeps_the_dependency_rules() {
    let manifest = fs::read_to_string(crate_dir().join("Cargo.toml")).expect("Cargo.toml");
    assert_eq!(manifest_problems(&manifest), Vec::<String>::new());
    assert!(dependency_names(&manifest).contains(&"filesquid-ocfl".to_string()));
}

#[test]
fn a_forbidden_dependency_is_reported() {
    let cases = [
        (
            "[dependencies]\nfilesquid-api = { path = \"../api\" }\n",
            "filesquid-api",
        ),
        (
            "[dependencies]\nfilesquid_native = { path = \"../native\" }\n",
            "filesquid-native",
        ),
        ("[dependencies]\nopenssl = \"0.10\"\n", "openssl"),
        ("[dependencies]\nautomerge = \"0.5\"\n", "automerge"),
        (
            "[dependencies]\nweb = { package = \"axum\", version = \"0.8\" }\n",
            "axum",
        ),
        (
            "[target.'cfg(unix)'.dependencies]\ntokio = \"1\"\n",
            "tokio",
        ),
        (
            "[build-dependencies]\nopenssl-sys = \"0.9\"\n",
            "openssl-sys",
        ),
        ("[dependencies]\ntokio.workspace = true\n", "tokio"),
        ("[dependencies.tokio]\nversion = \"1\"\n", "tokio"),
        (
            "[dependencies.layer]\npackage = \"filesquid-api\"\npath = \"../api\"\n",
            "filesquid-api",
        ),
        (
            "[dependencies]\nfilesquid-api = { path = \"../packages/api\" }\n",
            "filesquid-api",
        ),
    ];
    for (manifest, name) in cases {
        let problems = manifest_problems(manifest);
        assert!(
            problems.iter().any(|p| p.starts_with(name)),
            "{name}: {problems:?}"
        );
    }
    assert!(!manifest_problems("[[bin]]\nname = \"node\"\n").is_empty());
}

#[test]
fn dev_dependencies_are_not_library_dependencies() {
    assert!(manifest_problems("[dev-dependencies]\ntokio = \"1\"\n").is_empty());
}

#[test]
fn the_source_opens_no_socket() {
    let files = source_files(&crate_dir().join("src"));
    assert!(files.len() >= 9, "lib.rs and the eight modules: {files:?}");
    for file in files {
        let text = fs::read_to_string(&file).expect("source");
        assert_eq!(
            socket_markers(&text),
            Vec::<&str>::new(),
            "{}",
            file.display()
        );
    }
}

#[test]
fn a_listening_socket_is_reported() {
    let source = "fn serve() {\n    let l = std::net::TcpListener::bind(\"[::]:22\");\n}\n";
    let found = socket_markers(source);
    assert!(
        found.contains(&"TcpListener") && found.contains(&"std::net"),
        "{found:?}"
    );
    assert!(socket_markers("// TcpListener is never used here\n").is_empty());
}

#[test]
fn the_crate_refuses_a_wasm_build() {
    let lib = fs::read_to_string(crate_dir().join("src/lib.rs")).expect("lib.rs");
    assert!(lib.contains("#[cfg(target_family = \"wasm\")]\ncompile_error!("));
}

#[test]
fn a_dependent_other_than_the_cli_is_reported() {
    let dep = "filesquid-archive = { path = \"../archive\" }\n";
    let server = (
        "filesquid-server".to_string(),
        format!("[dependencies]\n{dep}"),
    );
    let cli_wide = (
        "filesquid-cli".to_string(),
        format!("[dependencies]\n{dep}"),
    );
    let cli_native = (
        "filesquid-cli".to_string(),
        format!("{NATIVE_TABLE}\n{dep}"),
    );
    let server_subtable = (
        "filesquid-server".to_string(),
        "[target.'cfg(unix)'.dependencies.filesquid-archive]\npath = \"../archive\"\n".to_string(),
    );
    assert_eq!(dependent_problems(&[server]).len(), 1);
    assert_eq!(dependent_problems(&[server_subtable]).len(), 1);
    assert_eq!(dependent_problems(&[cli_wide]).len(), 1);
    assert!(dependent_problems(&[cli_native]).is_empty());
}
