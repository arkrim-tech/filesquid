//! Structural validation of an OCFL 1.1 storage root (OCFL 1.1 section 4,
//! OCFL-S-004 as amended 2026-12-12).
//!
//! Checks the storage root's own directory level without reading inside any
//! object: root-level hierarchy guards (E090), the storage-root declaration
//! (E069, E080), unknown root files (ignored per OCFL 1.1 section 4.1), and
//! the `extensions/` directory (E112 when holding files directly, W016 for
//! unregistered extension sub-directory names).

use super::report::ValidationReport;
use super::root::{EXTENSIONS_DIR, REGISTERED_EXTENSIONS};
use crate::namaste::{DeclarationKind, MAX_DECLARATION_ENTRIES};
use crate::read::declaration::{
    check_declaration as check_contents, choose_declaration, too_many_declarations,
};
use crate::read::small::child;
use crate::read::ReadError;
use crate::storage::{StorageBackend, StorageError, MAX_DIR_ENTRIES};

/// Validate the OCFL 1.1 storage root at the root of `backend` without
/// reading inside any object (OCFL 1.1 sections 4.1 and 4.4, OCFL-S-004).
///
/// # Errors
///
/// [`ReadError::Storage`] for a backend error or a directory above
/// [`MAX_DIR_ENTRIES`]; [`ReadError::Format`] for a declaration above the
/// engine's parsing bound (OCFL-S-017); [`ReadError::UnsupportedVersion`] for
/// a storage root that declares an OCFL version other than 1.1. Every broken
/// OCFL rule (E069, E080, E090, E024, E112, W016) is recorded as a finding in
/// the returned [`ValidationReport`].
pub async fn validate_storage_root<B: StorageBackend>(
    backend: &B,
) -> Result<ValidationReport, ReadError> {
    let mut report = ValidationReport::new("");
    if !check_level_hierarchy(backend, "", &mut report).await? {
        return Ok(report);
    }
    let entries = backend.list_dir("", MAX_DIR_ENTRIES).await?;
    check_storage_root_declaration(backend, &entries.files, &mut report).await?;
    if entries
        .dirs
        .binary_search(&EXTENSIONS_DIR.to_string())
        .is_ok()
    {
        check_storage_root_extensions(backend, &mut report).await?;
    }
    tracing::debug!(
        errors = report.errors().len(),
        warnings = report.warnings().len(),
        "validated OCFL storage root"
    );
    Ok(report)
}

/// Run the one-level hierarchy check on `dir`, recording E024 for an empty
/// directory and E090 for a link. Returns `false` when validation must stop.
async fn check_level_hierarchy<B: StorageBackend>(
    backend: &B,
    dir: &str,
    report: &mut ValidationReport,
) -> Result<bool, ReadError> {
    match backend.check_hierarchy_level(dir, MAX_DIR_ENTRIES).await {
        Ok(()) => Ok(true),
        Err(StorageError::EmptyDirectoryForbidden { key }) => {
            report.add(
                "E024",
                key,
                "empty directories must not appear in a storage hierarchy",
            );
            Ok(true)
        }
        Err(StorageError::SymlinkForbidden { key } | StorageError::HardLinkForbidden { key }) => {
            report.add(
                "E090",
                key,
                "hard and soft links must not be used in a storage hierarchy",
            );
            Ok(false)
        }
        Err(other) => Err(other.into()),
    }
}

/// Check the storage root's conformance declaration (E069, E080). Unknown
/// files directly in the storage root are ignored (OCFL 1.1 section 4.1).
async fn check_storage_root_declaration<B: StorageBackend>(
    backend: &B,
    root_files: &[String],
    report: &mut ValidationReport,
) -> Result<(), ReadError> {
    let kind = DeclarationKind::StorageRoot;
    let mut names = Vec::new();
    let mut count = 0usize;
    for file in root_files {
        if file.starts_with("0=") {
            count = count.saturating_add(1);
            if names.len() < MAX_DECLARATION_ENTRIES {
                names.push(file.as_str());
            }
        }
    }
    if count > MAX_DECLARATION_ENTRIES {
        return report.record(too_many_declarations("", kind, count));
    }
    let declaration = match choose_declaration("", kind, names.into_iter()) {
        Ok(declaration) => declaration,
        Err(err) => return report.record(err),
    };
    match check_contents(backend, "", &declaration).await {
        Ok(()) => Ok(()),
        Err(err) => report.record(err),
    }
}

/// Check the storage root's `extensions/` directory (OCFL 1.1 section 4.4):
/// it MUST NOT contain any files directly (E112), and extension
/// sub-directories SHOULD use registered extension names (W016).
async fn check_storage_root_extensions<B: StorageBackend>(
    backend: &B,
    report: &mut ValidationReport,
) -> Result<(), ReadError> {
    if !check_level_hierarchy(backend, EXTENSIONS_DIR, report).await? {
        return Ok(());
    }
    let entries = backend.list_dir(EXTENSIONS_DIR, MAX_DIR_ENTRIES).await?;
    for name in &entries.files {
        report.add(
            "E112",
            child(EXTENSIONS_DIR, name),
            "storage root extensions directory may hold only extension sub-directories",
        );
    }
    for name in &entries.dirs {
        if !REGISTERED_EXTENSIONS.contains(&name.as_str()) {
            report.add(
                "W016",
                child(EXTENSIONS_DIR, name),
                "not a registered extension name",
            );
        }
    }
    Ok(())
}
