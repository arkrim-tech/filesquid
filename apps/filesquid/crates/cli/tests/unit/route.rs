//! Routing of `fsquid` arguments to module command runners (Task CLI-0.1).

use std::fs;
use std::path::PathBuf;

use filesquid_cli::{ambiguous_commands, resolve, run, usage, Route, MODULES, QUALIFIED_ONLY};

/// Build an owned argument vector from string literals.
fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn unique_command_runs_at_top_level() {
    let argv = args(&["get", "dcterms:title"]);
    match resolve(&argv) {
        Route::Run { module, args } => {
            assert_eq!(module.name, "metadata");
            assert_eq!(args, &argv[..]);
        }
        other => panic!("expected Run, got {other:?}"),
    }
}

#[test]
fn module_group_strips_the_module_name() {
    let argv = args(&["metadata", "get", "dcterms:title"]);
    match resolve(&argv) {
        Route::Run { module, args } => {
            assert_eq!(module.name, "metadata");
            assert_eq!(args, &argv[1..]);
        }
        other => panic!("expected Run, got {other:?}"),
    }
}

#[test]
fn bare_module_name_shows_module_help() {
    let argv = args(&["metadata"]);
    match resolve(&argv) {
        Route::Run { module, args } => {
            assert_eq!(module.name, "metadata");
            assert!(args.is_empty());
        }
        other => panic!("expected Run, got {other:?}"),
    }
}

#[test]
fn validate_without_module_needs_the_module() {
    let argv = args(&["validate", "dcterms:title"]);
    match resolve(&argv) {
        Route::NeedsModule { command, modules } => {
            assert_eq!(command, "validate");
            assert!(modules.contains(&"metadata"));
        }
        other => panic!("expected NeedsModule, got {other:?}"),
    }
    let err = run(&argv).expect_err("validate needs a module");
    assert!(err.contains("fsquid metadata validate"), "{err}");
}

#[test]
fn validate_with_module_runs() {
    let code = run(&args(&["metadata", "validate", "dcterms:title"])).expect("ok");
    assert_eq!(code, 0);
    let code = run(&args(&["metadata", "validate", "dcterms:name"])).expect("runs");
    assert_eq!(code, 1);
}

#[test]
fn unknown_command_is_an_error() {
    let argv = args(&["mods"]);
    assert!(matches!(resolve(&argv), Route::Unknown(ref c) if c == "mods"));
    let err = run(&argv).expect_err("unknown");
    assert!(err.contains("unknown command: mods"), "{err}");
}

#[test]
fn help_forms_resolve_to_help() {
    for argv in [args(&[]), args(&["help"]), args(&["-h"]), args(&["--help"])] {
        assert!(matches!(resolve(&argv), Route::Help), "{argv:?}");
    }
    assert_eq!(run(&args(&["help"])).expect("help"), 0);
}

#[test]
fn usage_names_fsquid_and_both_forms() {
    let text = usage();
    assert!(text.contains("fsquid <command> [args]"));
    assert!(text.contains("fsquid <module> <command> [args]"));
    assert!(text.contains("fsquid metadata validate"));
    assert!(!text.contains("filesquid-metadata <command>"));
}

#[test]
fn shared_command_names_are_qualifier_only() {
    for command in ambiguous_commands() {
        assert!(
            QUALIFIED_ONLY.contains(&command),
            "`{command}` is defined by two modules; add it to QUALIFIED_ONLY or rename it"
        );
    }
}

#[test]
fn module_names_are_not_command_names() {
    for module in MODULES {
        for other in MODULES {
            assert!(
                !other.commands.contains(&module.name),
                "module name `{}` is also a command",
                module.name
            );
        }
    }
}

#[test]
fn fsquid_is_the_only_cli_binary_in_the_workspace() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let hosts = ["filesquid-desktop", "filesquid-server"];
    for entry in fs::read_dir(&crates).expect("crates dir") {
        let manifest = entry.expect("entry").path().join("Cargo.toml");
        let Ok(text) = fs::read_to_string(&manifest) else {
            continue;
        };
        for name in bin_names(&text) {
            assert!(
                name == "fsquid" || hosts.contains(&name.as_str()),
                "{} declares CLI binary `{name}`; every CLI MUST be `fsquid`",
                manifest.display()
            );
        }
    }
}

/// Return the `name` of every `[[bin]]` table in a Cargo manifest.
fn bin_names(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_bin = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_bin = line == "[[bin]]";
            continue;
        }
        if let Some(value) = line.strip_prefix("name = ").filter(|_| in_bin) {
            names.push(value.trim_matches('"').to_string());
        }
    }
    names
}

#[test]
fn ocfl_commands_run_at_top_level_and_in_their_group() {
    let ocfl = MODULES
        .iter()
        .find(|module| module.name == "ocfl")
        .expect("the ocfl module group");
    for &command in ocfl.commands {
        let grouped = args(&["ocfl", command]);
        match resolve(&grouped) {
            Route::Run { module, args } => {
                assert_eq!(module.name, "ocfl");
                assert_eq!(args, [command.to_string()]);
            }
            other => panic!("expected the ocfl module for {grouped:?}, got {other:?}"),
        }
        let top = args(&[command]);
        if QUALIFIED_ONLY.contains(&command) {
            assert!(
                matches!(resolve(&top), Route::NeedsModule { .. }),
                "{top:?}"
            );
        } else {
            match resolve(&top) {
                Route::Run { module, args } => {
                    assert_eq!(module.name, "ocfl");
                    assert_eq!(args, [command.to_string()]);
                }
                other => panic!("expected the ocfl module for {top:?}, got {other:?}"),
            }
        }
    }
}

#[test]
fn every_ocfl_command_of_adr_036_is_routed() {
    let ocfl = MODULES
        .iter()
        .find(|module| module.name == "ocfl")
        .expect("the ocfl module group");
    let planned = [
        "stage",
        "status",
        "diff",
        "commit",
        "log",
        "checkout",
        "revert",
        "reinstate",
        "list",
        "cat",
        "validate",
    ];
    assert_eq!(ocfl.commands, planned);
}

#[test]
fn validate_names_both_grouped_forms() {
    let err = run(&args(&["validate"])).expect_err("validate needs a module");
    assert!(err.contains("fsquid metadata validate"), "{err}");
    assert!(err.contains("fsquid ocfl validate"), "{err}");
    assert!(usage().contains("fsquid ocfl validate"));
}

/// Return the package `version` declared in `[package]` of a Cargo manifest.
fn manifest_version(manifest: &str) -> String {
    let mut in_package = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if let Some(value) = line.strip_prefix("version = ").filter(|_| in_package) {
            return value.trim_matches('"').to_string();
        }
    }
    panic!("no [package] version found in Cargo.toml");
}

#[test]
fn version_forms_resolve_to_the_version() {
    for argv in [args(&["--version"]), args(&["-V"])] {
        assert!(matches!(resolve(&argv), Route::Version), "{argv:?}");
    }
    let manifest = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("cli Cargo.toml");
    let expected = format!("fsquid {}\n", manifest_version(&manifest));
    assert_eq!(filesquid_cli::version(), expected);
    assert_eq!(run(&args(&["--version"])).expect("version"), 0);
}

#[test]
fn the_ocfl_objects_a_command_names_are_read_for_the_journal() {
    let ocfl = MODULES
        .iter()
        .find(|module| module.name == "ocfl")
        .expect("the ocfl module group");
    let named = (ocfl.objects)(&args(&["commit", "--object", "some/dir"]));
    assert_eq!(named, [PathBuf::from("some/dir")]);
    assert!((ocfl.objects)(&args(&["validate", "--root", "store"])).is_empty());
    assert_eq!(ocfl.file_writers, ["stage", "checkout"]);
}

/// The Rust sources under `dir` (at most 4 levels deep), as `(path, text)`.
fn rust_sources(dir: &std::path::Path, depth: usize) -> Vec<(PathBuf, String)> {
    assert!(depth < 4, "{} is deeper than 4 levels", dir.display());
    let mut sources = Vec::new();
    for entry in fs::read_dir(dir).expect("source dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources.extend(rust_sources(&path, depth + 1));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).expect("source text");
            sources.push((path, text));
        }
    }
    sources
}

#[test]
fn fsquid_starts_no_listener_and_no_background_process() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut sources = rust_sources(&crates.join("cli/src"), 0);
    sources.extend(rust_sources(&crates.join("ocfl/src"), 0));
    sources.extend(rust_sources(&crates.join("metadata/src"), 0));
    assert!(
        sources.len() >= 20,
        "the CLI and module sources were not found"
    );
    let forbidden = [
        "std::net",
        "TcpListener",
        "UdpSocket",
        "UnixListener",
        "std::os::unix::net",
        "std::process::Command",
        "thread::spawn",
        "tokio",
    ];
    for (path, text) in &sources {
        for pattern in forbidden {
            assert!(
                !text.contains(pattern),
                "{} uses {pattern}: fsquid runs as a short-lived process with no socket",
                path.display()
            );
        }
    }
}
