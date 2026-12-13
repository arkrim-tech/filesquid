//! Task IO-D.4: the OCFL commands of `fsquid` (`filesquid_ocfl::cli`), run
//! against object directories and storage roots on the local filesystem
//! (OCFL-S-015, OCFL-S-016; ADR 036). Every command goes through the
//! runner's public entry point, as `filesquid-cli` calls it.

#[path = "../support/fixtures.rs"]
mod fixtures;

use std::fs;
use std::path::{Path, PathBuf};

use filesquid_ocfl::cli::{lease_prefix, object_dirs, run_to, COMMANDS, USAGE, WORK_DIR};
use filesquid_ocfl::storage::{complete_immediately, FsBackend};
use filesquid_ocfl::write::{LeaseConfig, LeaseStore, SystemClock};
use filesquid_ocfl::{VersionNum, VersionReservations};

/// The identifier of the object the tests create.
const ID: &str = "urn:uuid:0c4b5a1e-6d1f-4c58-9a57-2f1d6d0e7a11";

/// A fresh directory for one test, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("io-d.4-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        Self(fs::canonicalize(&dir).expect("resolved scratch dir"))
    }

    /// `name` inside the scratch directory, as text.
    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Run the OCFL commands with `args`; the result and what was printed.
fn fsq(args: &[&str]) -> (Result<i32, String>, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let result = run_to(&args, &mut out);
    (result, String::from_utf8(out).expect("utf-8 output"))
}

/// Run `args`, expect exit code 0 and answer what was printed.
fn ok(args: &[&str]) -> String {
    let (result, out) = fsq(args);
    assert_eq!(result, Ok(0), "{args:?} printed {out}");
    out
}

/// Write `bytes` to `path`, creating its directory.
fn write(path: &str, bytes: &[u8]) {
    let path = Path::new(path);
    fs::create_dir_all(path.parent().expect("parent")).expect("parent dir");
    fs::write(path, bytes).expect("write file");
}

/// The lines of `text`.
fn lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

/// Stage the working directory `work` for the object and commit it.
fn commit_tree(object: &str, work: &str, message: &str) -> String {
    ok(&["stage", work, "--object", object, "--id", ID]);
    ok(&["commit", "-m", message, "--object", object, "--id", ID])
}

/// An object with `v1` (`a.txt`, `docs/b.txt`) and `v2` (`a.txt` changed,
/// `docs/b.txt` deleted, `c.txt` added); answers the object directory.
fn two_versions(scratch: &Scratch) -> String {
    let object = scratch.path("object");
    let work = scratch.path("work");
    write(&format!("{work}/a.txt"), b"alpha");
    write(&format!("{work}/docs/b.txt"), b"beta");
    assert_eq!(commit_tree(&object, &work, "first"), "committed v1\n");
    stage_second(scratch);
    assert_eq!(
        ok(&["commit", "-m", "second", "--object", &object]),
        "committed v2\n"
    );
    object
}

/// Change the working directory to the second state and stage it.
fn stage_second(scratch: &Scratch) -> String {
    let work = scratch.path("work");
    write(&format!("{work}/a.txt"), b"alpha 2");
    write(&format!("{work}/c.txt"), b"gamma");
    fs::remove_dir_all(format!("{work}/docs")).expect("remove docs");
    ok(&["stage", &work, "--object", &scratch.path("object")])
}

/// Validate the object: exit code 0, a closing `valid` and no error
/// finding. The engine writes sha256 objects, so warnings (W004, and W007
/// for a version without message and user) are expected.
fn assert_valid(object: &str) {
    let report = ok(&["validate", "--object", object]);
    assert!(report.ends_with("valid\n"), "{report}");
    let errors: Vec<&str> = report.lines().filter(|l| l.starts_with('E')).collect();
    assert!(errors.is_empty(), "{report}");
    assert!(!report.contains("invalid"), "{report}");
}

/// The entry names of `dir`, sorted.
fn entries(dir: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// A storage root in `scratch` holding the pinned good fixture objects.
fn fixture_storage_root(scratch: &Scratch) -> String {
    let root = scratch.path("root");
    fs::create_dir_all(&root).expect("root");
    fs::write(format!("{root}/0=ocfl_1.1"), "ocfl_1.1\n").expect("declaration");
    let good = fixtures::tree().join("good-objects");
    for name in fixtures::objects(&good) {
        copy_tree(&good.join(&name), &Path::new(&root).join(&name), 0);
    }
    root
}

/// Copy the directory `from` to `to` (at most 16 levels deep).
fn copy_tree(from: &Path, to: &Path, depth: usize) {
    assert!(depth < 16, "fixture tree deeper than 16 levels");
    fs::create_dir_all(to).expect("create dir");
    for entry in fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target, depth + 1);
        } else {
            fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

#[test]
fn stage_and_commit_create_an_object_the_validator_accepts() {
    let scratch = Scratch::new("create");
    let (object, work) = (scratch.path("object"), scratch.path("work"));
    write(&format!("{work}/a.txt"), b"alpha");
    assert_eq!(commit_tree(&object, &work, "first"), "committed v1\n");
    assert_valid(&object);
    assert_eq!(
        entries(&object),
        [
            "0=ocfl_object_1.1",
            "inventory.json",
            "inventory.json.sha256",
            "v1"
        ],
        "no staging data inside the object"
    );
}

#[test]
fn status_and_diff_show_the_staged_changes() {
    let scratch = Scratch::new("status");
    let object = scratch.path("object");
    let work = scratch.path("work");
    write(&format!("{work}/a.txt"), b"alpha");
    write(&format!("{work}/docs/b.txt"), b"beta");
    commit_tree(&object, &work, "first");
    let staged = stage_second(&scratch);
    let status = ok(&["status", "--object", &object]);
    assert_eq!(staged, status, "stage prints the status");
    assert_eq!(
        lines(&status),
        [
            &format!("object {ID}"),
            "base v1",
            "head v1",
            "changed a.txt",
            "added c.txt",
            "deleted docs/b.txt",
        ]
    );
    assert_eq!(
        lines(&ok(&["diff", "--object", &object])),
        ["changed a.txt", "added c.txt", "deleted docs/b.txt"]
    );
}

#[test]
fn status_of_an_unchanged_object_says_nothing_is_staged() {
    let scratch = Scratch::new("clean");
    let object = two_versions(&scratch);
    assert_eq!(
        lines(&ok(&["status", "--object", &object])),
        [
            &format!("object {ID}"),
            "base v2",
            "head v2",
            "nothing staged"
        ]
    );
}

#[test]
fn diff_compares_two_versions() {
    let scratch = Scratch::new("diff");
    let object = two_versions(&scratch);
    assert_eq!(
        lines(&ok(&["diff", "v1", "v2", "--object", &object])),
        ["changed a.txt", "added c.txt", "deleted docs/b.txt"]
    );
    let (result, _) = fsq(&["diff", "v1", "v9", "--object", &object]);
    assert!(result.expect_err("no v9").contains("v9"));
    let (result, _) = fsq(&["diff", "v1", "--object", &object]);
    assert!(result.expect_err("one version").contains("two versions"));
}

#[test]
fn log_lists_versions_newest_first_with_user_and_message() {
    let scratch = Scratch::new("log");
    let object = two_versions(&scratch);
    write(&format!("{}/d.txt", scratch.path("work")), b"delta");
    ok(&["stage", &scratch.path("work"), "--object", &object]);
    let commit = [
        "commit",
        "--message",
        "third\tline",
        "--user-name",
        "Test Archivist",
        "--user-address",
        "mailto:archivist@example.org",
        "--object",
        &object,
    ];
    assert_eq!(ok(&commit), "committed v3\n");
    let log = ok(&["log", "--object", &object]);
    let rows: Vec<Vec<&str>> = lines(&log)
        .iter()
        .map(|l| l.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0][0], "v3");
    assert_eq!(rows[0][2], "Test Archivist <mailto:archivist@example.org>");
    assert_eq!(rows[0][3], "third\\tline", "control characters are escaped");
    assert_eq!((rows[1][0], rows[1][2], rows[1][3]), ("v2", "", "second"));
    assert_eq!((rows[2][0], rows[2][3]), ("v1", "first"));
    assert!(rows[0][1].ends_with('Z') && rows[0][1].len() == 20, "{log}");
}

#[test]
fn list_prints_the_digest_and_path_of_each_logical_file() {
    let scratch = Scratch::new("list");
    let object = two_versions(&scratch);
    let alpha = "8ed3f6ad685b959ead7022518e1af76cd816f8e8ec7ccdda1ed4018e8f2223f8";
    assert_eq!(
        lines(&ok(&["list", "v1", "--object", &object]))[0],
        format!("{alpha}  a.txt")
    );
    let head = ok(&["list", "--object", &object]);
    let paths: Vec<&str> = lines(&head)
        .iter()
        .map(|line| line.split_once("  ").expect("digest and path").1)
        .collect();
    assert_eq!(paths, ["a.txt", "c.txt"]);
}

#[test]
fn cat_prints_the_bytes_of_a_logical_file() {
    let scratch = Scratch::new("cat");
    let object = two_versions(&scratch);
    assert_eq!(ok(&["cat", "a.txt", "--object", &object]), "alpha 2");
    assert_eq!(
        ok(&["cat", "a.txt", "--version", "v1", "--object", &object]),
        "alpha"
    );
    let (result, out) = fsq(&["cat", "docs/b.txt", "--object", &object]);
    assert!(result.expect_err("not in v2").contains("docs/b.txt"));
    assert!(out.is_empty());
}

#[test]
fn checkout_writes_a_version_outside_the_object() {
    let scratch = Scratch::new("checkout");
    let object = two_versions(&scratch);
    let dest = scratch.path("out");
    let printed = ok(&["checkout", "v1", &dest, "--object", &object]);
    assert_eq!(lines(&printed), ["a.txt", "docs/b.txt"]);
    assert_eq!(fs::read(format!("{dest}/a.txt")).expect("a.txt"), b"alpha");
    assert_eq!(
        fs::read(format!("{dest}/docs/b.txt")).expect("b.txt"),
        b"beta"
    );
}

#[test]
fn checkout_into_an_ocfl_root_is_refused_before_anything_is_written() {
    let scratch = Scratch::new("checkout-inside");
    let object = two_versions(&scratch);
    let before = entries(&object);
    let inside = format!("{object}/copy");
    let (result, _) = fsq(&["checkout", "v1", &inside, "--object", &object]);
    assert!(result.is_err(), "{result:?}");
    let (result, _) = fsq(&["checkout", "v1", &object, "--object", &object]);
    assert!(result.is_err(), "{result:?}");
    assert_eq!(entries(&object), before);
    assert_valid(&object);
}

#[test]
fn revert_publishes_one_new_version_and_keeps_the_earlier_ones() {
    let scratch = Scratch::new("revert");
    let object = two_versions(&scratch);
    let v1_inventory = fs::read(format!("{object}/v1/inventory.json")).expect("v1");
    let v2_inventory = fs::read(format!("{object}/v2/inventory.json")).expect("v2");
    assert_eq!(
        ok(&["revert", "v1", "-m", "back", "--object", &object]),
        "committed v3\n"
    );
    assert_eq!(
        ok(&["list", "v3", "--object", &object]),
        ok(&["list", "v1", "--object", &object])
    );
    assert_eq!(
        fs::read(format!("{object}/v1/inventory.json")).expect("v1"),
        v1_inventory
    );
    assert_eq!(
        fs::read(format!("{object}/v2/inventory.json")).expect("v2"),
        v2_inventory
    );
    assert!(
        !Path::new(&format!("{object}/v3/content")).exists(),
        "no new bytes"
    );
    let (again, out) = fsq(&["revert", "v1", "--object", &object]);
    assert_eq!(again, Ok(1), "{out}");
    assert!(out.contains("nothing to commit"), "{out}");
    assert!(!Path::new(&format!("{object}/v4")).exists());
    assert_valid(&object);
}

#[test]
fn reinstate_brings_a_path_of_an_earlier_version_back() {
    let scratch = Scratch::new("reinstate");
    let object = two_versions(&scratch);
    let reinstate = ["reinstate", "v1", "docs/b.txt", "--object", &object];
    assert_eq!(ok(&reinstate), "committed v3\n");
    assert_eq!(ok(&["cat", "docs/b.txt", "--object", &object]), "beta");
    assert_eq!(ok(&["cat", "a.txt", "--object", &object]), "alpha 2");
    let (result, _) = fsq(&["reinstate", "v1", "--object", &object]);
    assert!(result.expect_err("no path").contains("logical path"));
}

#[test]
fn one_file_can_be_staged_removed_renamed_and_the_staging_reset() {
    let scratch = Scratch::new("single");
    let object = two_versions(&scratch);
    let file = scratch.path("loose/new name.bin");
    write(&file, b"loose");
    let staged = ok(&[
        "stage",
        "--file",
        &file,
        "--path",
        "kept/new.bin",
        "--object",
        &object,
    ]);
    assert!(staged.contains("added kept/new.bin"), "{staged}");
    let staged = ok(&["stage", "--remove", "c.txt", "--object", &object]);
    assert!(staged.contains("deleted c.txt"), "{staged}");
    let staged = ok(&["stage", "--rename", "a.txt", "z.txt", "--object", &object]);
    assert!(staged.contains("renamed a.txt -> z.txt"), "{staged}");
    assert_eq!(ok(&["commit", "--object", &object]), "committed v3\n");
    assert_eq!(ok(&["cat", "kept/new.bin", "--object", &object]), "loose");
    assert_eq!(ok(&["cat", "z.txt", "--object", &object]), "alpha 2");
    ok(&["stage", "--remove", "z.txt", "--object", &object]);
    let reset = ok(&["stage", "--reset", "--object", &object]);
    assert!(reset.ends_with("nothing staged\n"), "{reset}");
}

#[test]
fn a_commit_with_nothing_staged_publishes_nothing() {
    let scratch = Scratch::new("empty-commit");
    let object = two_versions(&scratch);
    let (result, out) = fsq(&["commit", "--object", &object]);
    assert_eq!(result, Ok(1));
    assert!(out.contains("nothing to commit"), "{out}");
    assert!(!Path::new(&format!("{object}/v3")).exists());
}

#[test]
fn a_new_object_needs_an_identifier_and_an_existing_one_checks_it() {
    let scratch = Scratch::new("id");
    let work = scratch.path("work");
    write(&format!("{work}/a.txt"), b"alpha");
    let fresh = scratch.path("fresh");
    let (result, _) = fsq(&["stage", &work, "--object", &fresh]);
    assert!(result.expect_err("no id").contains("--id"));
    assert!(!Path::new(&fresh).exists(), "nothing was created");
    let (result, _) = fsq(&[
        "stage",
        &scratch.path("typo"),
        "--object",
        &fresh,
        "--id",
        ID,
    ]);
    assert!(result.expect_err("no files").contains("holds no files"));
    let object = two_versions(&scratch);
    let (result, _) = fsq(&["status", "--object", &object, "--id", "urn:other"]);
    assert!(result.expect_err("wrong id").contains("urn:other"));
    for read in [vec!["log"], vec!["list"], vec!["cat", "a.txt"]] {
        let mut args = read.clone();
        args.extend(["--object", fresh.as_str()]);
        let (result, _) = fsq(&args);
        assert!(result.is_err(), "{read:?} of a directory without an object");
    }
}

#[test]
fn a_held_version_reservation_refuses_the_commit() {
    let scratch = Scratch::new("held");
    let object = two_versions(&scratch);
    stage_second_again(&scratch);
    let work_dir = std::env::temp_dir().join(WORK_DIR);
    let backend = FsBackend::with_default_staging(&work_dir).expect("work backend");
    let prefix = lease_prefix(Path::new(&object));
    let leases =
        LeaseStore::new(backend, &prefix, SystemClock, LeaseConfig::default()).expect("leases");
    let v3 = VersionNum::parse("v3").expect("v3");
    let held = complete_immediately(leases.reserve(ID, &v3, "another-writer"))
        .expect("ready")
        .expect("reserved");
    let (result, _) = fsq(&["commit", "--object", &object]);
    let refusal = result.expect_err("the reservation is held");
    assert!(refusal.contains("another-writer"), "{refusal}");
    assert!(
        !Path::new(&format!("{object}/v3")).exists(),
        "nothing published"
    );
    complete_immediately(leases.release(&held))
        .expect("ready")
        .expect("released");
    assert_eq!(ok(&["commit", "--object", &object]), "committed v3\n");
}

/// Stage one more change on the object of [`two_versions`].
fn stage_second_again(scratch: &Scratch) {
    let file = scratch.path("more.txt");
    write(&file, b"more");
    let object = scratch.path("object");
    ok(&[
        "stage", "--file", &file, "--path", "more.txt", "--object", &object,
    ]);
}

#[test]
fn validate_reports_each_broken_rule_and_exits_1() {
    let bad = fixtures::tree().join("bad-objects/E023_extra_file");
    let (result, out) = fsq(&["validate", "--object", &bad.to_string_lossy()]);
    assert_eq!(result, Ok(1), "{out}");
    assert!(out.contains("E023"), "{out}");
    assert!(out.ends_with("invalid\n"), "{out}");
}

#[test]
fn warnings_are_printed_and_do_not_fail_validation() {
    let warned = fixtures::tree().join("warn-objects/W004_uses_sha256");
    let out = ok(&["validate", "--object", &warned.to_string_lossy()]);
    assert!(out.contains("W004"), "{out}");
    assert!(out.ends_with("valid\n"), "{out}");
}

#[test]
fn validate_and_list_cover_every_object_of_a_storage_root() {
    let scratch = Scratch::new("root");
    let root = fixture_storage_root(&scratch);
    let report = ok(&["validate", "--root", &root]);
    let valid = lines(&report)
        .iter()
        .filter(|l| l.ends_with(": valid"))
        .count();
    assert_eq!(valid, 12, "{report}");
    assert!(report.ends_with("12 objects, 0 invalid\n"), "{report}");
    let listing = ok(&["list", "--root", &root]);
    assert_eq!(lines(&listing).len(), 12, "{listing}");
    assert!(
        listing.contains("spec-ex-full\tark:/12345/bcd987\tv3\n"),
        "{listing}"
    );
    let bad = fixtures::tree().join("bad-objects/E023_extra_file");
    copy_tree(&bad, &Path::new(&root).join("E023_extra_file"), 0);
    let (result, report) = fsq(&["validate", "--root", &root]);
    assert_eq!(result, Ok(1), "{report}");
    assert!(report.contains("E023_extra_file: invalid\n"), "{report}");
    assert!(report.ends_with("13 objects, 1 invalid\n"), "{report}");
}

#[test]
fn a_directory_that_is_not_a_storage_root_is_refused() {
    let scratch = Scratch::new("not-root");
    let object = two_versions(&scratch);
    let (result, _) = fsq(&["validate", "--root", &object]);
    assert!(result.is_err(), "an object root is not a storage root");
    let (result, _) = fsq(&["list", "--root", &scratch.path("missing")]);
    assert!(result.is_err(), "a missing directory is not a storage root");
    let (result, _) = fsq(&["validate", "--root", &object, "--object", &object]);
    assert!(result.expect_err("both").contains("--root"));
}

#[test]
fn control_characters_in_a_logical_path_are_escaped_when_printed() {
    let scratch = Scratch::new("escape");
    let object = two_versions(&scratch);
    let file = scratch.path("plain.txt");
    write(&file, b"plain");
    let odd = "odd\u{1b}[31mname.txt";
    let out = ok(&["stage", "--file", &file, "--path", odd, "--object", &object]);
    assert!(!out.contains('\u{1b}'), "{out:?}");
    assert!(out.contains("added odd\\u{1b}[31mname.txt"), "{out:?}");
}

#[test]
fn usage_errors_are_reported_and_help_is_printed() {
    assert_eq!(ok(&["help"]), USAGE);
    assert_eq!(ok(&[]), USAGE);
    for command in COMMANDS {
        assert!(
            USAGE.contains(&format!("\n  {command} ")),
            "{command} missing"
        );
    }
    let cases: [&[&str]; 6] = [
        &["frobnicate"],
        &["status", "--bogus"],
        &["status", "--object"],
        &["cat"],
        &["checkout", "v1"],
        &["stage"],
    ];
    for args in cases {
        let (result, out) = fsq(args);
        assert!(result.is_err(), "{args:?} should be a usage error");
        assert!(out.is_empty(), "{args:?} printed {out}");
    }
    let (result, _) = fsq(&["status", "--id", "--object", "x"]);
    assert!(result.expect_err("flag as value").contains("--id"));
}

#[test]
fn the_command_table_matches_adr_036() {
    assert_eq!(
        COMMANDS,
        [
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
            "validate"
        ]
    );
}

#[test]
fn object_dirs_names_the_object_directory_a_command_edits() {
    let args = |items: &[&str]| -> Vec<String> { items.iter().map(|s| s.to_string()).collect() };
    assert_eq!(
        object_dirs(&args(&["commit", "--object", "some/dir"])),
        [PathBuf::from("some/dir")]
    );
    assert_eq!(object_dirs(&args(&["status"])), [PathBuf::from(".")]);
    assert!(object_dirs(&args(&["validate", "--root", "store"])).is_empty());
}

#[test]
fn stage_refuses_an_empty_directory_and_any_overlap_with_the_object() {
    let scratch = Scratch::new("stage-refuse");
    let object = two_versions(&scratch);
    let empty = scratch.path("empty");
    fs::create_dir_all(&empty).expect("empty dir");
    let (result, _) = fsq(&["stage", &empty, "--object", &object]);
    assert!(result.expect_err("empty dir").contains("holds no files"));
    let (result, _) = fsq(&["stage", &object, "--object", &object]);
    assert!(result.expect_err("object root").contains("overlaps"));
    let parent = scratch.0.to_string_lossy().into_owned();
    let (result, _) = fsq(&["stage", &parent, "--object", &object]);
    assert!(result.expect_err("parent dir").contains("overlaps"));
    let inside = format!("{object}/v1");
    let (result, _) = fsq(&["stage", &inside, "--object", &object]);
    assert!(result.expect_err("inside object").contains("overlaps"));
}

#[test]
fn cat_emits_no_bytes_for_a_corrupted_file_and_accepts_dash_prefixed_paths() {
    let scratch = Scratch::new("cat-verify");
    let object = two_versions(&scratch);
    let dash_file = scratch.path("dash.txt");
    write(&dash_file, b"dashed");
    ok(&[
        "stage",
        "--file",
        &dash_file,
        "--path",
        "-notes.txt",
        "--object",
        &object,
    ]);
    ok(&["commit", "-m", "dash", "--object", &object]);
    assert_eq!(
        ok(&["cat", "--object", &object, "--", "-notes.txt"]),
        "dashed"
    );
    let corrupt_path = format!("{object}/v1/content/a.txt");
    fs::write(&corrupt_path, b"corrupted").expect("corrupt content");
    let (result, out) = fsq(&["cat", "a.txt", "--version", "v1", "--object", &object]);
    assert!(result.is_err(), "corrupted file must fail");
    assert!(
        out.is_empty(),
        "corrupted file must not emit partial bytes, got {out:?}"
    );
}
