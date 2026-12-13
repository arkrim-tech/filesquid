//! The OCFL commands of the `fsquid` CLI: stage, status, diff, commit, log,
//! checkout, revert, reinstate, list, cat and validate (Task IO-D.4;
//! [ADR 036](../../../../../../resources/architecture/036-single-fsquid-cli.md)).
//!
//! The `filesquid-cli` crate builds the only CLI binary, `fsquid`, and
//! routes the `ocfl` module group here through [`run`]. This crate ships no
//! binary (OCFL-S-006). FileSquid hosts link the library and never shell
//! out to these commands.
//!
//! Every command is built on the crate's public API alone (OCFL-S-015):
//! the change model for everything that stages or publishes, the read API
//! for log, list and cat, and the validator. The commands reach bytes only
//! through [`FsBackend`](crate::storage::FsBackend), and they start no
//! background process and open no socket: each run does its work and ends.
//!
//! Where things live:
//!
//! - `--object <dir>` is an OCFL object directory (default `.`); the object
//!   is the directory itself, wherever it lies in a storage root.
//! - `--root <dir>` is an OCFL storage root, for `list` and `validate`.
//! - Staged changes and version reservations live in the work directory
//!   [`WORK_DIR`] of the system temporary directory, outside every OCFL
//!   root. The staging area is found again by later runs, so `stage` and
//!   `commit` can be separate runs. It is working data: reading an object
//!   never needs it, and when the temporary directory is cleared the
//!   staged changes are gone and the object is unchanged.
//!
//! Exit codes of [`run`]: 0 for success, 1 when `validate` finds an error
//! or a publication had nothing to publish; a refusal or usage error is
//! returned as its message.

mod args;
mod change;
mod local;
mod read;
mod text;

use std::io::Write;
use std::path::PathBuf;

use args::Parsed;
pub use local::{lease_prefix, WORK_DIR};

/// Usage text for the OCFL commands of `fsquid`.
pub const USAGE: &str = "\
fsquid ocfl — OCFL 1.1 objects and storage roots (via filesquid-ocfl)

Usage:
  fsquid <command> [args] [--object <dir>] [--id <object-id>]
  fsquid ocfl <command> [args] [--object <dir>] [--id <object-id>]

Commands:
  stage <directory>       Stage a directory as the whole working state
  stage --file <file> --path <logical-path>
                          Stage one file as a logical path
  stage --remove <logical-path>
                          Stage the removal of a logical path
  stage --rename <from> <to>
                          Stage the rename of a logical path
  stage --reset           Discard everything staged
  status                  Print the staged changes, their base and the head
  diff [<from> <to>]      Print the staged changes, or the changes between
                          two versions
  commit [-m <message>] [--user-name <name>] [--user-address <uri>]
                          Publish the staged changes as one new version
  log                     Print the versions, newest first: version, created,
                          user and message, separated by tabs
  checkout <version> <directory>
                          Write a version's files to a directory outside
                          every OCFL root
  revert <version>        Publish a new version with the state of <version>
  reinstate <version> <logical-path>...
                          Publish a new version that brings paths of
                          <version> back
  list [<version>]        Print the sha256 digest and logical path of each
                          file (the head by default)
  list --root <dir>       Print the objects of a storage root: directory,
                          identifier and head, separated by tabs
  cat <logical-path> [--version <version>]
                          Write a logical file to standard output
  validate                Check the object against OCFL 1.1 and print each
                          finding (always run as `fsquid ocfl validate`)
  validate --root <dir>   Check every object of a storage root
  help                    Show this help

--object is an OCFL object directory (default `.`). --id names the object:
required to create one in a directory without an object, and checked
against an existing object's identifier. revert and reinstate take the
version flags of commit.

Staged changes are kept outside the object, in the system temporary
directory, until `commit` publishes them as one version. Earlier versions
are never modified. validate exits with 1 when it finds an error.
";

/// OCFL command names, as routed by `fsquid`. `help` is handled by
/// [`run`] and is not a command name, so no two modules share it.
pub const COMMANDS: &[&str] = &[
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

/// Run an OCFL command and print to standard output. `args` start with
/// the command name. Reads and writes files as the command says.
///
/// # Returns
///
/// The process exit code.
///
/// # Errors
///
/// The message of a usage error or of a refusal.
pub fn run(args: &[String]) -> Result<i32, String> {
    let mut stdout = std::io::stdout().lock();
    run_to(args, &mut stdout)
}

/// [`run`], printing to `out` instead of standard output.
///
/// # Errors
///
/// As [`run`], and a failed write to `out`.
pub fn run_to(args: &[String], out: &mut dyn Write) -> Result<i32, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return print(out, USAGE).map(|()| 0);
    };
    if matches!(command, "help" | "-h" | "--help") {
        return print(out, USAGE).map(|()| 0);
    }
    let parsed = Parsed::parse(&args[1..])?;
    match command {
        "stage" => change::stage(&parsed, out),
        "status" => change::status(&parsed, out),
        "diff" => change::diff(&parsed, out),
        "commit" => change::commit(&parsed, out),
        "checkout" => change::checkout(&parsed, out),
        "revert" => change::revert(&parsed, out),
        "reinstate" => change::reinstate(&parsed, out),
        "log" => read::log(&parsed, out),
        "list" => read::list(&parsed, out),
        "cat" => read::cat(&parsed, out),
        "validate" => read::validate(&parsed, out),
        other => Err(format!("unknown command: {other}\n{USAGE}")),
    }
}

/// The OCFL object directories the arguments of a command name (command
/// first): `--object`, or `.` without it; none for a command on a storage
/// root (`--root`), which never changes an object. `fsquid` reads the
/// committed heads of these directories to tell whether a command changed
/// state. Pure.
pub fn object_dirs(args: &[String]) -> Vec<PathBuf> {
    let named = |flag: &str| {
        args.windows(2)
            .find(|pair| pair[0] == flag)
            .map(|pair| PathBuf::from(&pair[1]))
    };
    if named("--root").is_some() {
        return Vec::new();
    }
    vec![named("--object").unwrap_or_else(|| PathBuf::from("."))]
}

/// Write `text` to `out` and flush it.
///
/// # Errors
///
/// The message of the failed write.
fn print(out: &mut dyn Write, text: &str) -> Result<(), String> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|err| format!("the output could not be written: {err}"))
}
