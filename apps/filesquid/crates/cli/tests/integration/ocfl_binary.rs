//! Task IO-D.4: the `fsquid` binary carries the OCFL command group
//! (ADR 036). It prints its version, validates a storage root built from the
//! pinned OCFL fixtures, journals the OCFL commands that change state or
//! fail, and reserves versions in the lease store the metadata commands use.

use filesquid_api::journal::{JournalEntry, JournalQuery, JournalStore, Outcome};
use filesquid_native::{SqliteJournal, JOURNAL_FILE};
use filesquid_ocfl::cli::{lease_prefix, WORK_DIR};
use filesquid_ocfl::storage::{complete_immediately, FsBackend};
use filesquid_ocfl::write::{LeaseConfig, LeaseStore, SystemClock};
use filesquid_ocfl::{VersionNum, VersionReservations};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const OBJECT_ID: &str = "urn:uuid:5b0f6c0e-2c0d-4d0a-9d55-0a6b1b0a2f31";

/// A fresh, empty directory for one test (removed on drop).
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("io-d.4-bin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        Self(fs::canonicalize(&dir).expect("resolved scratch dir"))
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn text(&self, name: &str) -> String {
        self.path(name).to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Run the `fsquid` binary with `args` and its journal in `<scratch>/data`.
fn fsquid(scratch: &Scratch, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fsquid"))
        .args(args)
        .env("FILESQUID_DATA_DIR", scratch.path("data"))
        .output()
        .expect("run fsquid")
}

/// The standard output of a run that succeeded.
fn stdout_of(out: Output) -> String {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).expect("utf-8")
}

/// Every entry of the journal in `<scratch>/data`, oldest first.
fn journal(scratch: &Scratch) -> Vec<JournalEntry> {
    let path = scratch.path("data").join(JOURNAL_FILE);
    let journal = SqliteJournal::open(&path, "test").expect("journal");
    let mut entries = journal
        .query(&JournalQuery::default())
        .expect("query")
        .entries;
    entries.sort_by_key(|entry| entry.id);
    entries
}

/// The pinned OCFL 1.1 fixture tree of `filesquid-ocfl` (test data).
fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ocfl/tests/fixtures/ocfl/1.1")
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

/// A storage root in `scratch` that holds the pinned good fixture objects.
fn fixture_storage_root(scratch: &Scratch) -> String {
    let root = scratch.path("root");
    copy_tree(&fixtures().join("good-objects"), &root, 0);
    fs::write(root.join("0=ocfl_1.1"), "ocfl_1.1\n").expect("declaration");
    root.to_string_lossy().into_owned()
}

/// Create the object `<scratch>/object` with one committed file.
fn committed_object(scratch: &Scratch) -> String {
    let object = scratch.text("object");
    let file = scratch.text("a.txt");
    fs::write(&file, b"alpha").expect("file");
    let named = ["--object", object.as_str(), "--id", OBJECT_ID];
    let stage = [
        &["stage", "--file", file.as_str(), "--path", "a.txt"],
        &named[..],
    ]
    .concat();
    stdout_of(fsquid(scratch, &stage));
    let commit = [&["commit", "-m", "first"], &named[..]].concat();
    assert_eq!(stdout_of(fsquid(scratch, &commit)), "committed v1\n");
    object
}

#[test]
fn the_binary_prints_its_version_without_a_journal() {
    let scratch = Scratch::new("version");
    let out = fsquid(&scratch, &["--version"]);
    let expected = format!("fsquid {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout_of(out), expected);
    assert!(
        !scratch.path("data").exists(),
        "the version needs no journal"
    );
}

#[test]
fn the_binary_validates_a_fixture_storage_root() {
    let scratch = Scratch::new("validate-root");
    let root = fixture_storage_root(&scratch);
    let report = stdout_of(fsquid(&scratch, &["ocfl", "validate", "--root", &root]));
    assert!(report.ends_with("12 objects, 0 invalid\n"), "{report}");
    assert!(report.contains("spec-ex-full: valid\n"), "{report}");
    assert!(
        journal(&scratch).is_empty(),
        "a clean validation changes nothing"
    );
}

#[test]
fn an_invalid_object_fails_validation_and_is_journaled() {
    let scratch = Scratch::new("validate-bad");
    let bad = fixtures().join("bad-objects/E023_extra_file");
    let out = fsquid(
        &scratch,
        &["ocfl", "validate", "--object", &bad.to_string_lossy()],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("E023"));
    let entries = journal(&scratch);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].operation, "cli.ocfl.validate");
    assert_eq!(entries[0].outcome, Outcome::Failed);
}

#[test]
fn validate_without_its_module_names_both_grouped_forms() {
    let scratch = Scratch::new("validate-bare");
    let out = fsquid(&scratch, &["validate"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("fsquid ocfl validate"), "{stderr}");
    assert!(stderr.contains("fsquid metadata validate"), "{stderr}");
}

#[test]
fn stage_and_commit_are_journaled_with_opaque_ids_only() {
    let scratch = Scratch::new("journal");
    let object = committed_object(&scratch);
    let report = stdout_of(fsquid(&scratch, &["ocfl", "validate", "--object", &object]));
    assert!(report.ends_with("valid\n"), "{report}");
    assert_eq!(
        stdout_of(fsquid(&scratch, &["cat", "a.txt", "--object", &object])),
        "alpha"
    );
    let entries = journal(&scratch);
    let operations: Vec<(&str, Outcome)> = entries
        .iter()
        .map(|entry| (entry.operation.as_str(), entry.outcome))
        .collect();
    assert_eq!(
        operations,
        [
            ("cli.ocfl.stage", Outcome::Succeeded),
            ("cli.ocfl.commit", Outcome::Succeeded)
        ]
    );
    let committed = serde_json::to_string(&entries[1]).expect("json");
    assert!(
        committed.contains(&format!("{OBJECT_ID}@v1")),
        "{committed}"
    );
    let all = serde_json::to_string(&entries).expect("json");
    assert!(
        !all.contains("a.txt") && !all.contains("alpha") && !all.contains(&scratch.text("")),
        "{all}"
    );
}

#[test]
fn a_held_reservation_refuses_ocfl_and_metadata_writers_alike() {
    let scratch = Scratch::new("held");
    let object = committed_object(&scratch);
    let work = FsBackend::with_default_staging(std::env::temp_dir().join(WORK_DIR)).expect("work");
    let prefix = lease_prefix(Path::new(&object));
    let leases =
        LeaseStore::new(work, &prefix, SystemClock, LeaseConfig::default()).expect("leases");
    let v2 = VersionNum::parse("v2").expect("v2");
    let held = complete_immediately(leases.reserve(OBJECT_ID, &v2, "another-writer"))
        .expect("ready")
        .expect("reserved");
    let named = ["--object", object.as_str()];
    let file = scratch.text("a.txt");
    fs::write(&file, b"alpha 2").expect("file");
    let stage = [
        &["stage", "--file", file.as_str(), "--path", "a.txt"],
        &named[..],
    ]
    .concat();
    stdout_of(fsquid(&scratch, &stage));
    let commit = fsquid(&scratch, &[&["ocfl", "commit"], &named[..]].concat());
    assert_eq!(commit.status.code(), Some(2), "{commit:?}");
    assert!(String::from_utf8_lossy(&commit.stderr).contains("another-writer"));
    let set = fsquid(
        &scratch,
        &[&["set", "dcterms:title", "Held"], &named[..]].concat(),
    );
    assert!(!set.status.success(), "{set:?}");
    assert!(String::from_utf8_lossy(&set.stderr).contains("another-writer"));
    assert!(
        !Path::new(&object).join("v2").exists(),
        "nothing was published"
    );
    complete_immediately(leases.release(&held))
        .expect("ready")
        .expect("released");
    let commit = fsquid(&scratch, &[&["ocfl", "commit"], &named[..]].concat());
    assert_eq!(stdout_of(commit), "committed v2\n");
}
