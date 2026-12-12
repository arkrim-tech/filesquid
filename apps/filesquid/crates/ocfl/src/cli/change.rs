//! The change-model commands: stage, status, diff, commit, checkout,
//! revert and reinstate. Each is built on [`ChangeModel`](crate::ChangeModel)
//! alone, the engine's only write path (OCFL-S-015, OCFL-S-016).

use std::io::Write;
use std::path::Path;

use super::args::Parsed;
use super::local::{block, open_backend, Model, ObjectDir};
use super::print;
use super::text::{change_lines, error_text, shown, status_lines};
use crate::change::{ChangeError, VersionMeta};
use crate::inventory::User;
use crate::storage::StorageBackend;
use crate::write::{rfc3339_utc, Clock, CommitReceipt, SystemClock};
use crate::VersionNum;

/// The flags that name the object.
const OBJECT: [&str; 2] = ["--object", "--id"];

/// The flags of a command that publishes a version.
const PUBLISH: [&str; 5] = [
    "--object",
    "--id",
    "--message",
    "--user-name",
    "--user-address",
];

/// The flags of `stage`.
const STAGE: [&str; 7] = [
    "--object", "--id", "--file", "--path", "--remove", "--rename", "--reset",
];

/// The argument summary of `stage`.
const STAGE_USAGE: &str = "stage <directory> | --file <file> --path <logical path> | \
                           --remove <logical path> | --rename <from> <to> | --reset";

/// What one `stage` run does.
#[derive(Debug, PartialEq, Eq)]
enum StageAction<'a> {
    /// Stage a directory as the whole working state.
    Tree(&'a str),
    /// Stage one file as a logical path.
    File {
        /// The file on disk.
        file: &'a str,
        /// The logical path it becomes.
        path: &'a str,
    },
    /// Stage the removal of a logical path.
    Remove(&'a str),
    /// Stage the rename of a logical path.
    Rename(&'a str, &'a str),
    /// Discard everything staged.
    Reset,
}

/// The one action the arguments of `stage` ask for. Pure.
///
/// # Errors
///
/// The usage of `stage` when they ask for none, or for more than one.
fn stage_action<'a>(parsed: &Parsed<'a>) -> Result<StageAction<'a>, String> {
    let usage = || format!("usage: fsquid ocfl {STAGE_USAGE}");
    let mut actions = Vec::new();
    if let [dir] = parsed.positionals.as_slice() {
        actions.push(StageAction::Tree(dir));
    }
    if let (Some(file), Some(path)) = (parsed.value("--file"), parsed.value("--path")) {
        actions.push(StageAction::File { file, path });
    }
    if let Some(path) = parsed.value("--remove") {
        actions.push(StageAction::Remove(path));
    }
    if let Some((from, to)) = parsed.pair("--rename") {
        actions.push(StageAction::Rename(from, to));
    }
    if parsed.has("--reset") {
        actions.push(StageAction::Reset);
    }
    let lone_flag = parsed.has("--file") != parsed.has("--path");
    if actions.len() != 1 || parsed.positionals.len() > 1 || lone_flag {
        return Err(usage());
    }
    actions.pop().ok_or_else(usage)
}

/// `stage`: change what is staged for the object, then print the status
/// (writes the staging area in the work directory and `out`).
///
/// # Errors
///
/// A usage error, or the change model's refusal.
pub(super) fn stage(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("stage", &STAGE)?;
    let action = stage_action(parsed)?;
    let dir = ObjectDir::open(parsed)?;
    let model = dir.model()?;
    apply_stage(&action, dir.storage().root(), &model)?;
    print_status(&model, out)
}

/// Apply `action` to the staging area of `model` (file I/O).
///
/// # Errors
///
/// The change model's refusal, or a working directory or file that cannot
/// be read.
fn apply_stage(
    action: &StageAction<'_>,
    object_root: &Path,
    model: &Model<'_>,
) -> Result<(), String> {
    let staged = match action {
        StageAction::Tree(dir) => return stage_tree(dir, object_root, model),
        StageAction::File { file, path } => return stage_file(file, path, model),
        StageAction::Remove(path) => block(model.stage_remove(path))?,
        StageAction::Rename(from, to) => block(model.stage_rename(from, to))?,
        StageAction::Reset => block(model.reset())?,
    };
    staged.map_err(|err| error_text(&err))
}

/// Stage the directory `dir` as the whole working state (file I/O). A
/// directory without files, or one that equals, contains or lies inside the
/// object root, is refused.
///
/// # Errors
///
/// A message for a directory that overlaps the object, holds no file or cannot
/// be read, or the change model's refusal.
fn stage_tree(dir: &str, object_root: &Path, model: &Model<'_>) -> Result<(), String> {
    let source = open_backend(dir)?;
    if object_root.starts_with(source.root()) || source.root().starts_with(object_root) {
        return Err(format!(
            "{dir} overlaps the object directory; stage a working directory outside the OCFL object"
        ));
    }
    let first = block(source.list("", None, 1))?.map_err(|err| error_text(&err))?;
    if first.keys.is_empty() {
        return Err(format!(
            "{dir} holds no files; nothing was staged (use --remove to stage a removal)"
        ));
    }
    block(model.stage_tree(&source, ""))?.map_err(|err| error_text(&err))
}

/// Stage the file `file` as the logical path `path` (file I/O).
///
/// # Errors
///
/// A message for a file name that is not UTF-8 or has no name, or the
/// change model's refusal.
fn stage_file(file: &str, path: &str, model: &Model<'_>) -> Result<(), String> {
    let location = Path::new(file);
    let name = location
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{file} does not name a file"))?;
    let parent = match location.parent().and_then(Path::to_str) {
        Some("") | None => ".",
        Some(parent) => parent,
    };
    let source = open_backend(parent)?;
    block(model.stage_file(path, &source, name))?
        .map(|_digest| ())
        .map_err(|err| error_text(&err))
}

/// Print the status of `model` to `out` (file I/O).
///
/// # Errors
///
/// The change model's refusal, or a failed write to `out`.
fn print_status(model: &Model<'_>, out: &mut dyn Write) -> Result<i32, String> {
    let status = block(model.status())?.map_err(|err| error_text(&err))?;
    print(out, &status_lines(&status))?;
    Ok(0)
}

/// `status`: print what is staged, its base and the head (file I/O).
///
/// # Errors
///
/// A usage error, or the change model's refusal.
pub(super) fn status(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("status", &OBJECT)?;
    parsed.exactly(0, "status")?;
    let dir = ObjectDir::open(parsed)?;
    print_status(&dir.model()?, out)
}

/// `diff`: print the staged changes, or the changes between two versions
/// (file I/O).
///
/// # Errors
///
/// A usage error, a version the object lacks, or the change model's
/// refusal.
pub(super) fn diff(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("diff", &OBJECT)?;
    let dir = ObjectDir::open(parsed)?;
    let model = dir.model()?;
    let changes = match parsed.positionals.as_slice() {
        [] => {
            block(model.status())?
                .map_err(|err| error_text(&err))?
                .changes
        }
        [from, to] => {
            block(model.diff(&version(from)?, &version(to)?))?.map_err(|err| error_text(&err))?
        }
        _ => return Err("diff takes no version (the staged changes) or two versions".into()),
    };
    print(out, &change_lines(&changes))?;
    Ok(0)
}

/// `commit`: publish everything staged as one new version (writes the
/// object and `out`).
///
/// # Errors
///
/// A usage error, a conflict, a held reservation, or another refusal of
/// the write path.
pub(super) fn commit(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("commit", &PUBLISH)?;
    parsed.exactly(0, "commit [-m <message>]")?;
    let meta = version_meta(parsed)?;
    let dir = ObjectDir::open(parsed)?;
    let model = dir.model()?;
    report_publication(block(model.commit(meta))?, out)
}

/// `revert`: publish a new version with the logical state of an earlier
/// one (writes the object and `out`).
///
/// # Errors
///
/// As [`commit`], or a version the object lacks.
pub(super) fn revert(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("revert", &PUBLISH)?;
    let target = version(parsed.exactly(1, "revert <version> [-m <message>]")?[0])?;
    let meta = version_meta(parsed)?;
    let dir = ObjectDir::open(parsed)?;
    let model = dir.model()?;
    report_publication(block(model.revert(&target, meta))?, out)
}

/// `reinstate`: publish a new version that brings logical paths of an
/// earlier version back (writes the object and `out`).
///
/// # Errors
///
/// As [`commit`], or a version or path the object lacks.
pub(super) fn reinstate(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("reinstate", &PUBLISH)?;
    let [source, paths @ ..] = parsed.positionals.as_slice() else {
        return Err(reinstate_usage());
    };
    if paths.is_empty() {
        return Err(reinstate_usage());
    }
    let source = version(source)?;
    let meta = version_meta(parsed)?;
    let dir = ObjectDir::open(parsed)?;
    let model = dir.model()?;
    report_publication(block(model.reinstate(&source, paths, meta))?, out)
}

/// The usage of `reinstate`.
fn reinstate_usage() -> String {
    "usage: fsquid ocfl reinstate <version> <logical path>... [-m <message>]".to_string()
}

/// Print the outcome of a publication to `out` and answer the exit code:
/// 0 for a new version, 1 when the logical state is unchanged and nothing
/// was published.
///
/// # Errors
///
/// The change model's refusal. A version that was published while the
/// staging area could not be cleared is printed as committed and then
/// reported as an error that names `stage --reset`.
fn report_publication(
    result: Result<CommitReceipt, ChangeError>,
    out: &mut dyn Write,
) -> Result<i32, String> {
    match result {
        Ok(receipt) => {
            print(out, &format!("committed {}\n", receipt.version))?;
            Ok(0)
        }
        Err(ChangeError::NothingToCommit) => {
            print(out, "nothing to commit: the logical state is unchanged\n")?;
            Ok(1)
        }
        Err(ChangeError::StagingNotCleared { receipt, reason }) => {
            print(out, &format!("committed {}\n", receipt.version))?;
            Err(format!(
                "{} was published, but the staging area was not cleared ({reason}); \
                 inspect it with `fsquid ocfl status` and discard it with \
                 `fsquid ocfl stage --reset`",
                receipt.version
            ))
        }
        Err(err) => Err(error_text(&err)),
    }
}

/// `checkout`: write the logical state of a version to a directory
/// outside every OCFL root and print the paths written (file I/O).
///
/// # Errors
///
/// A usage error, a destination inside an OCFL root, a version the object
/// lacks, or a failed copy.
pub(super) fn checkout(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("checkout", &OBJECT)?;
    let [source, dest] = parsed.exactly(2, "checkout <version> <directory>")? else {
        return Err("checkout takes a version and a directory".into());
    };
    let source = version(source)?;
    let dir = ObjectDir::open(parsed)?;
    let dest_backend = open_backend(dest)?;
    if dest_backend.root().starts_with(dir.storage().root()) {
        return Err(format!(
            "{dest} is inside the object directory; a checkout never writes into an OCFL root"
        ));
    }
    let model = dir.model()?;
    let keys =
        block(model.checkout(&source, &dest_backend, ""))?.map_err(|err| error_text(&err))?;
    let lines: String = keys.iter().map(|key| shown(key.as_str()) + "\n").collect();
    print(out, &lines)?;
    Ok(0)
}

/// The version named `name`.
///
/// # Errors
///
/// A message for a name that is not an OCFL version name.
pub(super) fn version(name: &str) -> Result<VersionNum, String> {
    VersionNum::parse(name).map_err(|err| format!("{name}: {}", error_text(&err)))
}

/// The metadata of a new version: `created` now (RFC 3339 UTC), and the
/// message and user the flags give. Reads the system clock.
///
/// # Errors
///
/// A message for `--user-address` without `--user-name`, or a system
/// clock set before 1970.
fn version_meta(parsed: &Parsed<'_>) -> Result<VersionMeta, String> {
    let now = SystemClock
        .now_millis()
        .ok_or("the system clock is set before 1970; no version was published")?;
    let mut meta = VersionMeta::new(rfc3339_utc(now));
    if let Some(message) = parsed.value("--message") {
        meta = meta.with_message(message);
    }
    match (parsed.value("--user-name"), parsed.value("--user-address")) {
        (Some(name), address) => Ok(meta.with_user(User {
            name: name.to_string(),
            address: address.map(str::to_string),
        })),
        (None, Some(_)) => Err("--user-address needs --user-name".to_string()),
        (None, None) => Ok(meta),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stage action of `items`.
    fn action(items: &[&str]) -> Result<String, String> {
        let args: Vec<String> = items.iter().map(|item| item.to_string()).collect();
        let parsed = Parsed::parse(&args)?;
        stage_action(&parsed).map(|action| format!("{action:?}"))
    }

    #[test]
    fn stage_takes_exactly_one_action() {
        assert_eq!(action(&["dir"]), Ok("Tree(\"dir\")".to_string()));
        assert_eq!(action(&["--reset"]), Ok("Reset".to_string()));
        assert!(action(&[]).is_err());
        assert!(action(&["dir", "--reset"]).is_err());
        assert!(action(&["a", "b"]).is_err());
        assert!(action(&["--file", "f"]).is_err());
        assert!(action(&["--path", "p", "--remove", "q"]).is_err());
    }

    #[test]
    fn a_user_address_needs_a_user_name() {
        let args = vec![
            "--user-address".to_string(),
            "mailto:a@example.org".to_string(),
        ];
        let parsed = Parsed::parse(&args).expect("parsed");
        assert!(version_meta(&parsed).is_err());
    }
}
