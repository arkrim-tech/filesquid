//! The read-only commands: log, list, cat and validate. They read through
//! the engine's read and validation API and never write into an object or
//! storage root (OCFL-S-019).

use std::io::Write;

use super::args::Parsed;
use super::change::version;
use super::local::{block, object_arg, open_backend, read_object};
use super::print;
use super::text::{error_text, log_line, shown};
use crate::read::{LogicalFileReader, Object, StorageRoot};
use crate::storage::{FsBackend, MAX_CHUNK_BYTES, MAX_OBJECT_BYTES};
use crate::validate::{validate_object, ValidationReport};

/// The flags that name the object.
const OBJECT: [&str; 2] = ["--object", "--id"];

/// Most chunks `cat` reads: enough for the largest file a backend stores.
const MAX_CAT_CHUNKS: u64 = MAX_OBJECT_BYTES / MAX_CHUNK_BYTES + 1;

/// Open the object in `storage` for reading, checking `--id` against the
/// object's identifier (file I/O).
///
/// # Errors
///
/// A message when the directory holds no readable object, or another
/// object than `--id` names.
fn open_object<'a>(
    storage: &'a FsBackend,
    parsed: &Parsed<'_>,
) -> Result<Object<'a, FsBackend>, String> {
    let object = read_object(storage)?;
    match parsed.value("--id") {
        Some(id) if id != object.id() => Err(format!(
            "{} holds the object {:?}, not {id:?}",
            object_arg(parsed),
            object.id()
        )),
        _ => Ok(object),
    }
}

/// `log`: print every committed version, newest first (file I/O).
///
/// # Errors
///
/// A usage error, or an object that cannot be read.
pub(super) fn log(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("log", &OBJECT)?;
    parsed.exactly(0, "log")?;
    let storage = open_backend(object_arg(parsed))?;
    let object = open_object(&storage, parsed)?;
    let lines: String = object.history().iter().rev().map(log_line).collect();
    print(out, &lines)?;
    Ok(0)
}

/// `list`: print the digest and logical path of each file of a version
/// (the head by default), or, with `--root`, the objects of a storage
/// root (file I/O).
///
/// # Errors
///
/// A usage error, a version the object lacks, or a directory that cannot
/// be read.
pub(super) fn list(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("list", &["--object", "--id", "--root"])?;
    if let Some(root) = root_arg(parsed)? {
        parsed.exactly(0, "list --root <directory>")?;
        return list_root(root, out);
    }
    let storage = open_backend(object_arg(parsed))?;
    let object = open_object(&storage, parsed)?;
    let wanted = match parsed.positionals.as_slice() {
        [] => object.head().clone(),
        [name] => version(name)?,
        _ => return Err("usage: fsquid ocfl list [<version>]".into()),
    };
    let state = object.state(&wanted).map_err(|err| error_text(&err))?;
    let lines: String = state
        .files()
        .map(|file| format!("{}  {}\n", file.digest, shown(&file.path)))
        .collect();
    print(out, &lines)?;
    Ok(0)
}

/// The storage root `--root` names, when given. Pure.
///
/// # Errors
///
/// A message when `--root` is given together with `--object` or `--id`.
fn root_arg<'a>(parsed: &Parsed<'a>) -> Result<Option<&'a str>, String> {
    let Some(root) = parsed.value("--root") else {
        return Ok(None);
    };
    if parsed.has("--object") || parsed.has("--id") {
        return Err(
            "--root names a storage root; it cannot be combined with --object or --id".into(),
        );
    }
    Ok(Some(root))
}

/// Print each object of the storage root `root`: its root directory,
/// identifier and head, separated by tabs (file I/O).
///
/// # Errors
///
/// A directory that is not a readable OCFL 1.1 storage root, or an object
/// in it that cannot be opened.
fn list_root(root: &str, out: &mut dyn Write) -> Result<i32, String> {
    let backend = open_backend(root)?;
    let storage_root = block(StorageRoot::open(&backend))?.map_err(|err| error_text(&err))?;
    let mut lines = String::new();
    for object_root in storage_root.objects() {
        let object = block(storage_root.open_object(object_root))?
            .map_err(|err| format!("{}: {}", shown(object_root), error_text(&err)))?;
        lines.push_str(&format!(
            "{}\t{}\t{}\n",
            shown(object_root),
            shown(object.id()),
            object.head()
        ));
    }
    print(out, &lines)?;
    Ok(0)
}

/// Drain `reader` to verify the file's digest before emitting bytes.
/// Returns `Some(bytes)` when the whole file fit in one chunk (already
/// verified), or `None` when a second streaming pass is needed (file I/O).
///
/// # Errors
///
/// Bytes that do not match their digest, a backend read error, or a file
/// larger than the largest file a backend stores.
fn verify_before_emit(
    reader: &mut LogicalFileReader<'_, FsBackend>,
    path: &str,
) -> Result<Option<Vec<u8>>, String> {
    let Some(first) = block(reader.next_chunk())?.map_err(|err| error_text(&err))? else {
        return Ok(Some(Vec::new()));
    };
    if block(reader.next_chunk())?
        .map_err(|err| error_text(&err))?
        .is_none()
    {
        return Ok(Some(first));
    }
    for _ in 2..MAX_CAT_CHUNKS {
        if block(reader.next_chunk())?
            .map_err(|err| error_text(&err))?
            .is_none()
        {
            return Ok(None);
        }
    }
    Err(format!(
        "{path} is larger than the largest file a backend stores"
    ))
}

/// `cat`: write the bytes of one logical file of a version (the head by
/// default) to `out`, verifying its digest before emitting bytes (file I/O).
///
/// # Errors
///
/// A usage error, a version or path the object lacks, bytes that do not
/// match their digest, or a failed write to `out`.
pub(super) fn cat(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("cat", &["--object", "--id", "--version"])?;
    let path = parsed.exactly(1, "cat <logical path> [--version <version>]")?[0];
    let storage = open_backend(object_arg(parsed))?;
    let object = open_object(&storage, parsed)?;
    let wanted = match parsed.value("--version") {
        Some(name) => version(name)?,
        None => object.head().clone(),
    };
    let mut reader = object
        .stream_file(&wanted, path, MAX_CHUNK_BYTES)
        .map_err(|err| error_text(&err))?;
    if let Some(bytes) = verify_before_emit(&mut reader, path)? {
        out.write_all(&bytes).map_err(|err| err.to_string())?;
        return out.flush().map(|()| 0).map_err(|err| err.to_string());
    }
    let mut reader = object
        .stream_file(&wanted, path, MAX_CHUNK_BYTES)
        .map_err(|err| error_text(&err))?;
    for _ in 0..MAX_CAT_CHUNKS {
        let Some(chunk) = block(reader.next_chunk())?.map_err(|err| error_text(&err))? else {
            return out.flush().map(|()| 0).map_err(|err| err.to_string());
        };
        out.write_all(&chunk).map_err(|err| err.to_string())?;
    }
    Err(format!(
        "{path} is larger than the largest file a backend stores"
    ))
}

/// `validate`: check the object `--object` names, or every object of the
/// storage root `--root` names, against OCFL 1.1 and print each finding
/// (file I/O). Exit code 0 when everything is valid, 1 otherwise; warnings
/// never make an object invalid.
///
/// # Errors
///
/// A usage error, or a directory that cannot be validated at all.
pub(super) fn validate(parsed: &Parsed<'_>, out: &mut dyn Write) -> Result<i32, String> {
    parsed.only("validate", &["--object", "--root"])?;
    parsed.exactly(0, "validate [--object <directory> | --root <directory>]")?;
    if let Some(root) = root_arg(parsed)? {
        return validate_root(root, out);
    }
    let storage = open_backend(object_arg(parsed))?;
    let report = block(validate_object(&storage, ""))?.map_err(|err| error_text(&err))?;
    let verdict = match report.is_valid() {
        true => "valid\n",
        false => "invalid\n",
    };
    print(out, &(finding_lines(&report) + verdict))?;
    Ok(i32::from(!report.is_valid()))
}

/// Validate every object of the storage root `root` and print its
/// findings, one verdict line per object and a closing count (file I/O).
///
/// # Errors
///
/// A directory that is not a readable OCFL 1.1 storage root, or an object
/// that cannot be validated at all.
fn validate_root(root: &str, out: &mut dyn Write) -> Result<i32, String> {
    let backend = open_backend(root)?;
    let storage_root = block(StorageRoot::open(&backend))?.map_err(|err| error_text(&err))?;
    let mut invalid = 0_usize;
    for object_root in storage_root.objects() {
        let report = block(validate_object(&backend, object_root))?
            .map_err(|err| format!("{}: {}", shown(object_root), error_text(&err)))?;
        let verdict = match report.is_valid() {
            true => "valid",
            false => "invalid",
        };
        invalid += usize::from(!report.is_valid());
        let lines = format!(
            "{}{}: {verdict}\n",
            finding_lines(&report),
            shown(object_root)
        );
        print(out, &lines)?;
    }
    let count = storage_root.objects().len();
    print(out, &format!("{count} objects, {invalid} invalid\n"))?;
    Ok(i32::from(invalid > 0))
}

/// One line per finding of `report`, errors first.
fn finding_lines(report: &ValidationReport) -> String {
    report
        .errors()
        .iter()
        .chain(report.warnings())
        .map(|finding| shown(&finding.to_string()) + "\n")
        .collect()
}
