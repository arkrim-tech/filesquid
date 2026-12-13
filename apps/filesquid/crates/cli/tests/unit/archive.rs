//! Task AN-1.0: the archive layer's commands in the one `fsquid` binary
//! (ADR 036 as noted on 2026-12-12, ADR 043, AR-S-002, AR-S-006).
//!
//! The manifest tests run on every platform. The routing tests run where the
//! archive layer is linked: native Linux and macOS builds with the `archive`
//! feature, which is on by default.

use std::fs;
use std::path::PathBuf;

/// The crate's own manifest text.
fn manifest() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    fs::read_to_string(path).expect("Cargo.toml")
}

#[test]
fn the_archive_layer_is_an_optional_dependency_of_native_targets_only() {
    let text = manifest();
    let table = "[target.'cfg(any(target_os = \"linux\", target_os = \"macos\"))'.dependencies]\n";
    let start = text.find(table).expect("the Linux and macOS target table");
    let after = &text[start + table.len()..];
    let body = after.split("\n[").next().unwrap_or_default();
    let line = body
        .lines()
        .find(|line| line.starts_with("filesquid-archive"))
        .expect("filesquid-archive in the native target table");
    assert!(line.contains("optional = true"), "{line}");
    assert_eq!(
        text.matches("filesquid-archive").count() - text.matches("dep:filesquid-archive").count(),
        1,
        "named in one table only"
    );
}

#[test]
fn the_archive_feature_gates_the_dependency_and_is_on_by_default() {
    let text = manifest();
    assert!(text.contains("archive = [\"dep:filesquid-archive\"]"));
    assert!(text.contains("default = [\"archive\"]"));
}

#[cfg(all(feature = "archive", any(target_os = "linux", target_os = "macos")))]
mod routed {
    use filesquid_cli::{resolve, run, usage, Route, MODULES};

    /// Build an owned argument vector from string literals.
    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    /// The module name and the routed arguments of `argv`.
    fn routed(argv: &[String]) -> (&'static str, Vec<String>) {
        match resolve(argv) {
            Route::Run { module, args } => (module.name, args.to_vec()),
            other => panic!("expected Run, got {other:?}"),
        }
    }

    #[test]
    fn archive_is_a_module_group() {
        assert!(MODULES.iter().any(|m| m.name == "archive"));
        assert!(usage().contains("Modules: metadata, ocfl, archive"));
    }

    #[test]
    fn deposit_and_sync_run_at_the_top_level() {
        for command in ["deposit", "sync"] {
            let argv = args(&[command, "--to", "node-a"]);
            assert_eq!(routed(&argv), ("archive", argv.clone()));
        }
    }

    #[test]
    fn deposit_and_sync_run_in_the_archive_group() {
        for command in ["deposit", "sync"] {
            let argv = args(&["archive", command]);
            assert_eq!(routed(&argv), ("archive", args(&[command])));
        }
    }

    #[test]
    fn the_bare_group_prints_its_help() {
        assert_eq!(run(&args(&["archive"])), Ok(0));
        assert_eq!(run(&args(&["archive", "help"])), Ok(0));
        assert!(usage().contains("fsquid archive deposit"));
    }

    #[test]
    fn a_command_that_is_not_built_fails() {
        let err = run(&args(&["deposit"])).expect_err("not built");
        assert!(err.contains("not built"), "{err}");
    }

    #[test]
    fn archive_commands_name_no_object_and_write_no_file() {
        let module = MODULES
            .iter()
            .find(|m| m.name == "archive")
            .expect("archive");
        assert!((module.objects)(&args(&["deposit", "--object", "x"])).is_empty());
        assert!(module.file_writers.is_empty());
    }
}
