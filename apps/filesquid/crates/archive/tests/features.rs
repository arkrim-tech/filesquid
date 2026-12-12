//! Cucumber harness for the archive layer Gherkin under `tests/features/`.
//!
//! Each run clears `tests/allure-results/` and writes
//! `tests/allure-results/cucumber-junit.xml` with one `<testcase>` per scenario.
//!
//! The crate is a skeleton (Task AN-1.0). Steps are bound here for what the
//! skeleton already does: its modules, its dependencies, who may link it, its
//! command table and the wording of its help (AR-S-001 to AR-S-006, AR-S-063).
//! Every other scenario states behaviour that later rows of the crate plan
//! build; its steps have no definition yet and the run reports them as
//! skipped, never as passed. [`BOUND_STEPS`] fails the run when a bound step
//! stops matching its feature text and would silently join the skipped ones.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cucumber::writer::Stats as _;
use cucumber::{given, then, when, writer, World, WriterExt as _};

#[path = "support/scan.rs"]
#[allow(dead_code)]
mod scan;

use scan::{
    crate_dir, dependency_names, dependent_problems, manifest_problems, socket_markers,
    source_files, table_naming, ALLOWED_FILESQUID, NATIVE_TABLE,
};

/// Steps that pass today. A lower count means a bound step no longer matches.
const BOUND_STEPS: usize = 44;

/// Most workspace crates the manifest step reads (AGENTS.md section 22).
const MAX_CRATES: usize = 64;

/// World state for the archive layer scenarios.
#[derive(Debug, Default, World)]
struct ArchiveWorld {
    /// Module names read from the crate.
    modules: Vec<String>,
    /// `(crate name, manifest text)` of the workspace or of a synthetic one.
    manifests: Vec<(String, String)>,
    /// Problems the dependent check reported.
    problems: Vec<String>,
    /// The archive crate's manifest or root source, as last read.
    text: String,
    /// Socket markers found by the source scan.
    markers: Vec<String>,
    /// Outcome of the last archive command.
    outcome: Option<Result<i32, String>>,
}

/// The manifest text of crate directory `dir` under the workspace's `crates/`.
fn read_manifest(dir: &Path) -> Option<(String, String)> {
    let text = fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    let name = text
        .lines()
        .find_map(|line| line.strip_prefix("name = "))?
        .trim_matches('"')
        .to_string();
    Some((name, text))
}

#[when("I list the public modules of the archive layer crate")]
fn when_modules(world: &mut ArchiveWorld) {
    world.modules = filesquid_archive::MODULES
        .iter()
        .map(|m| m.to_string())
        .collect();
}

#[then(expr = "they should be {string}")]
fn then_modules(world: &mut ArchiveWorld, expected: String) {
    assert_eq!(world.modules.join(", "), expected);
}

#[then("every module should start with its documentation")]
fn then_module_docs(world: &mut ArchiveWorld) {
    for module in &world.modules {
        let path = crate_dir().join(format!("src/{module}.rs"));
        let text = fs::read_to_string(&path).expect("module source");
        assert!(text.starts_with("//! "), "{module}");
    }
}

#[when("I read the manifests of the workspace")]
fn when_workspace(world: &mut ArchiveWorld) {
    let crates = crate_dir().join("..");
    let entries = fs::read_dir(crates).expect("crates directory");
    world.manifests = entries
        .take(MAX_CRATES)
        .filter_map(|entry| read_manifest(&entry.expect("entry").path()))
        .collect();
    assert!(world.manifests.len() >= 11, "{}", world.manifests.len());
}

#[then(expr = "only {string} should name {string} as a dependency")]
fn then_only_dependent(world: &mut ArchiveWorld, dependent: String, package: String) {
    let naming: Vec<&str> = world
        .manifests
        .iter()
        .filter(|(_, text)| table_naming(text, &package).is_some())
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(naming, [dependent.as_str()]);
    assert_eq!(dependent_problems(&world.manifests), Vec::<String>::new());
}

/// The `filesquid-cli` manifest among the manifests read.
fn cli_manifest(world: &ArchiveWorld) -> &str {
    let found = world.manifests.iter().find(|(n, _)| n == "filesquid-cli");
    &found.expect("filesquid-cli manifest").1
}

#[then("that dependency should sit in the target table for Linux and macOS")]
fn then_native_table(world: &mut ArchiveWorld) {
    let table = table_naming(cli_manifest(world), "filesquid-archive");
    assert_eq!(table.as_deref(), Some(NATIVE_TABLE));
}

#[then(expr = "it should be optional behind the feature {string}")]
fn then_optional(world: &mut ArchiveWorld, feature: String) {
    let manifest = cli_manifest(world);
    let line = manifest
        .lines()
        .find(|line| line.starts_with("filesquid-archive"))
        .expect("dependency line");
    assert!(line.contains("optional = true"), "{line}");
    let gate = format!("{feature} = [\"dep:filesquid-archive\"]");
    assert!(manifest.contains(&gate), "{gate}");
}

#[given(expr = "a workspace in which {string} depends on the archive layer as {}")]
fn given_forbidden_edge(world: &mut ArchiveWorld, name: String, kind: String) {
    let table = match kind.trim() {
        "a build dependency" => "[build-dependencies]",
        "a dev dependency" => "[dev-dependencies]",
        _ => "[dependencies]",
    };
    let optional = if kind.contains("optional") {
        ", optional = true"
    } else {
        ""
    };
    let manifest = format!("{table}\nfilesquid-archive = {{ path = \"../archive\"{optional} }}\n");
    world.manifests = vec![(name, manifest)];
}

#[when("the archive isolation check runs")]
fn when_isolation_check(world: &mut ArchiveWorld) {
    world.problems = dependent_problems(&world.manifests);
}

#[then(expr = "it should fail and name {string}")]
fn then_check_fails(world: &mut ArchiveWorld, name: String) {
    assert!(
        world.problems.iter().any(|p| p.starts_with(&name)),
        "{:?}",
        world.problems
    );
}

#[when("I read the crate root")]
fn when_crate_root(world: &mut ArchiveWorld) {
    world.text = fs::read_to_string(crate_dir().join("src/lib.rs")).expect("lib.rs");
}

#[then("it should refuse to compile for a wasm target")]
fn then_wasm_refused(world: &mut ArchiveWorld) {
    let guard = "#[cfg(target_family = \"wasm\")]\ncompile_error!(";
    assert!(world.text.contains(guard));
}

#[when("I read the archive layer's manifest")]
fn when_manifest(world: &mut ArchiveWorld) {
    world.text = fs::read_to_string(crate_dir().join("Cargo.toml")).expect("Cargo.toml");
}

#[then(expr = "its only FileSquid dependency should be {string}")]
fn then_only_engine(world: &mut ArchiveWorld, engine: String) {
    let filesquid: Vec<String> = dependency_names(&world.text)
        .into_iter()
        .filter(|name| name.starts_with("filesquid"))
        .collect();
    assert_eq!(filesquid, [engine.as_str()]);
    assert_eq!(ALLOWED_FILESQUID, [engine.as_str()]);
}

#[then("it should name no forbidden dependency")]
fn then_no_forbidden(world: &mut ArchiveWorld) {
    assert_eq!(manifest_problems(&world.text), Vec::<String>::new());
}

#[then("it should declare no binary")]
fn then_no_binary(world: &mut ArchiveWorld) {
    assert!(!world.text.contains("[[bin]]"));
}

#[when("I scan the archive layer's source")]
fn when_scan(world: &mut ArchiveWorld) {
    let files = source_files(&crate_dir().join("src"));
    assert!(files.len() >= 9, "{files:?}");
    for file in files {
        let text = fs::read_to_string(&file).expect("source");
        world
            .markers
            .extend(socket_markers(&text).iter().map(|m| m.to_string()));
    }
}

#[then("no listening-socket API should be named")]
fn then_no_socket(world: &mut ArchiveWorld) {
    assert_eq!(world.markers, Vec::<String>::new());
}

#[then(expr = "the archive command group should be {string} with the commands {string}")]
fn then_group(_world: &mut ArchiveWorld, group: String, commands: String) {
    assert_eq!(filesquid_archive::GROUP, group);
    assert_eq!(filesquid_archive::COMMANDS.join(", "), commands);
}

#[then("the group name should not be a command name")]
fn then_group_not_command(_world: &mut ArchiveWorld) {
    assert!(!filesquid_archive::COMMANDS.contains(&filesquid_archive::GROUP));
}

#[then("the help should name both forms of each command")]
fn then_both_forms(_world: &mut ArchiveWorld) {
    for command in filesquid_archive::COMMANDS {
        let usage = filesquid_archive::USAGE;
        assert!(usage.contains(&format!("fsquid {command}")), "{command}");
        assert!(
            usage.contains(&format!("fsquid archive {command}")),
            "{command}"
        );
    }
}

#[when(expr = "I run the archive command {string}")]
fn when_run(world: &mut ArchiveWorld, command: String) {
    world.outcome = Some(filesquid_archive::run(&[command]));
}

/// The error message of the last archive command.
fn refusal(world: &ArchiveWorld) -> &str {
    let outcome = world.outcome.as_ref().expect("a command ran");
    outcome.as_ref().expect_err("the command was refused")
}

#[then("it should fail with a message that says it is not built")]
fn then_not_built(world: &mut ArchiveWorld) {
    assert!(refusal(world).contains("not built"), "{}", refusal(world));
}

#[then("it should fail as an unknown archive command")]
fn then_unknown(world: &mut ArchiveWorld) {
    assert!(refusal(world).contains("unknown archive command"));
}

#[then(expr = "the message should not repeat {string}")]
fn then_no_echo(world: &mut ArchiveWorld, input: String) {
    assert!(!refusal(world).contains(&input), "{}", refusal(world));
}

#[when("I read the archive command help")]
fn when_help(world: &mut ArchiveWorld) {
    world.text = filesquid_archive::USAGE.to_lowercase();
}

#[then(expr = "it should not say {string}, {string}, {string} or {string}")]
fn then_no_claims(world: &mut ArchiveWorld, a: String, b: String, c: String, d: String) {
    for banned in [a, b, c, d] {
        assert!(!world.text.contains(&banned), "{banned}");
    }
}

#[then("it should say what is not built yet")]
fn then_says_not_built(world: &mut ArchiveWorld) {
    assert!(world.text.contains("not built yet"));
}

/// Remove a directory tree, treating "already absent" as success.
fn remove_dir_if_present(path: &Path) {
    match fs::remove_dir_all(path) {
        Ok(()) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => panic!("remove {}: {err}", path.display()),
    }
}

#[tokio::main]
async fn main() {
    let results_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/allure-results");
    remove_dir_if_present(&results_dir);
    fs::create_dir_all(&results_dir).expect("allure-results");
    let features = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/features");
    let junit = fs::File::create(results_dir.join("cucumber-junit.xml")).expect("junit file");
    let writer = ArchiveWorld::cucumber()
        .with_writer(
            writer::Basic::stdout()
                .summarized()
                .tee::<ArchiveWorld, _>(writer::JUnit::for_tee(junit, 0))
                .normalized(),
        )
        .run(features)
        .await;
    let passed = writer.passed_steps();
    println!(
        "archive features: {passed} steps passed, {} skipped (not built yet)",
        writer.skipped_steps()
    );
    if writer.execution_has_failed() || writer.parsing_errors() > 0 {
        std::process::exit(1);
    }
    if passed != BOUND_STEPS {
        eprintln!("expected {BOUND_STEPS} passed steps, got {passed}: a bound step no longer matches its feature text, or BOUND_STEPS was not updated with a new binding");
        std::process::exit(1);
    }
}
