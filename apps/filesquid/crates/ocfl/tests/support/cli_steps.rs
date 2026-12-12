//! Step definitions for the `fsquid` OCFL command scenarios of
//! `reusable_ocfl_engine_F-051.feature` (IO-D.4). Each scenario runs the
//! command runner `filesquid_ocfl::cli::run_to`, as `filesquid-cli` routes
//! to it, against an object directory in a scratch directory.

use std::fs;
use std::path::PathBuf;

use cucumber::{given, then, when};
use filesquid_ocfl::cli::run_to;

use crate::OcflWorld;

/// The identifier of the object the scenarios create.
const OBJECT_ID: &str = "urn:uuid:3f1e2d4c-5b6a-4978-8c9d-0e1f2a3b4c5d";

/// What the `fsquid` command scenarios carry between steps.
#[derive(Debug, Default)]
pub struct CliState {
    /// The scratch directory, removed when the scenario ends.
    scratch: Option<CliScratch>,
    /// The result and output of the last command.
    last: Option<(Result<i32, String>, String)>,
}

/// A scratch directory removed on drop.
#[derive(Debug)]
struct CliScratch(PathBuf);

impl Drop for CliScratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `name` inside the scenario's scratch directory, as text.
fn path(world: &OcflWorld, name: &str) -> String {
    let scratch = world.cli.scratch.as_ref().expect("a working directory");
    scratch.0.join(name).to_string_lossy().into_owned()
}

/// Run the OCFL commands with `args` on the scenario's object and keep the
/// result.
fn run(world: &mut OcflWorld, args: &[&str]) {
    let object = path(world, "object");
    let mut argv: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    argv.extend(["--object".to_string(), object]);
    let mut out = Vec::new();
    let result = run_to(&argv, &mut out);
    world.cli.last = Some((result, String::from_utf8(out).expect("utf-8 output")));
}

/// The output of the last command, which must have exited with `code`.
fn output(world: &OcflWorld, code: i32) -> &str {
    let (result, out) = world.cli.last.as_ref().expect("a command ran");
    assert_eq!(result, &Ok(code), "{out}");
    out
}

#[given("a working directory with two files for fsquid")]
fn working_directory(world: &mut OcflWorld) {
    static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("io-d.4-bdd-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("work/docs")).expect("work dir");
    fs::write(dir.join("work/a.txt"), b"alpha").expect("a.txt");
    fs::write(dir.join("work/docs/b.txt"), b"beta").expect("b.txt");
    world.cli.scratch = Some(CliScratch(fs::canonicalize(&dir).expect("resolved")));
}

#[when("I stage the directory and commit it with the fsquid OCFL commands")]
fn stage_and_commit(world: &mut OcflWorld) {
    let work = path(world, "work");
    run(world, &["stage", &work, "--id", OBJECT_ID]);
    output(world, 0);
    run(world, &["commit", "-m", "first", "--id", OBJECT_ID]);
}

#[then(expr = "fsquid should report that it committed {string}")]
fn committed(world: &mut OcflWorld, version: String) {
    assert_eq!(output(world, 0), format!("committed {version}\n"));
}

#[then("fsquid ocfl validate should find no error in the object")]
fn validates(world: &mut OcflWorld) {
    run(world, &["validate"]);
    let report = output(world, 0);
    assert!(report.ends_with("valid\n"), "{report}");
    assert!(
        !report.lines().any(|line| line.starts_with('E')),
        "{report}"
    );
}

#[then("the object directory should hold no staging data")]
fn no_staging_data(world: &mut OcflWorld) {
    let mut names: Vec<String> = fs::read_dir(path(world, "object"))
        .expect("object dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    let expected = [
        "0=ocfl_object_1.1",
        "inventory.json",
        "inventory.json.sha256",
        "v1",
    ];
    assert_eq!(names, expected);
}

#[when(expr = "I revert the object to {string} with fsquid")]
fn revert(world: &mut OcflWorld, version: String) {
    run(world, &["revert", &version]);
}

#[then("fsquid should publish nothing and exit with 1")]
fn nothing_published(world: &mut OcflWorld) {
    let report = output(world, 1);
    assert!(report.contains("nothing to commit"), "{report}");
    assert!(!PathBuf::from(path(world, "object")).join("v2").exists());
}

#[when(expr = "I check {string} out into the object directory with fsquid")]
fn checkout_inside(world: &mut OcflWorld, version: String) {
    let inside = path(world, "object/copy");
    run(world, &["checkout", &version, &inside]);
}

#[then("fsquid should refuse the checkout")]
fn checkout_refused(world: &mut OcflWorld) {
    let (result, _) = world.cli.last.as_ref().expect("a command ran");
    let refusal = result.as_ref().expect_err("refused");
    assert!(refusal.contains("OCFL root"), "{refusal}");
    assert!(!PathBuf::from(path(world, "object/copy")).exists());
}
