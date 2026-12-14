//! Where an aggregate object lives in a library's storage root (API-S-039;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 1 and 9, amended 2026-12-12).
//!
//! - One **aggregate** object for the library itself and for each collection, folder and
//!   virtual collection at `aggregates/<aggregate-id>`, object identifier
//!   `urn:uuid:<aggregate-id>`. The library aggregate's identifier is the library's.
//! - An aggregate object holds only its record `metadata/<aggregate-uuid>.metadata.md`
//!   (the `filesquid-metadata` aggregate record, MD-S-015) and the history files each
//!   version binds under `provenance/`. The library aggregate may also hold
//!   `metadata/namespaces.md` (API-S-035, MD-S-012), which the profile leaves untouched
//!   through rebuilds (the namespace registry routes move there in Task API-F2.37). It
//!   holds no content bytes.
//! - The derived snapshot is not an OCFL object and has no identifier (Decision 11,
//!   amended 2026-12-12). `urn:filesquid:snapshot:<library-id>` names nothing and MUST NOT
//!   be given to any object.
//!
//! Every function here is pure.

use super::layout::segment;
use super::CanonicalError;
use filesquid_core::LibraryId;
use filesquid_metadata::item::is_uuid_v4;

/// The folder of a storage root that holds one object per aggregate.
pub const AGGREGATES_ROOT: &str = "aggregates";

/// The logical directory of an aggregate object's record.
pub const RECORD_DIR: &str = "metadata";

/// Suffix of a record's file name: `<uuid>.metadata.md`.
pub const RECORD_SUFFIX: &str = ".metadata.md";

/// Prefix of the identifier of every file object and aggregate object.
pub const OBJECT_ID_PREFIX: &str = "urn:uuid:";

/// The OCFL object identifier of the aggregate `aggregate_id`.
pub fn aggregate_object_id(aggregate_id: &str) -> String {
    format!("{OBJECT_ID_PREFIX}{aggregate_id}")
}

/// The object root of the aggregate `aggregate_id` inside its library's storage root.
///
/// # Errors
/// [`CanonicalError::InvalidIdentifier`] when the identifier cannot name a path segment.
pub fn aggregate_object_root(aggregate_id: &str) -> Result<String, CanonicalError> {
    Ok(format!("{AGGREGATES_ROOT}/{}", segment(aggregate_id)?))
}

/// The logical path of the record of the aggregate `aggregate_id` inside its object.
///
/// # Errors
/// [`CanonicalError::InvalidIdentifier`] when the identifier cannot name a path segment.
pub fn aggregate_record_path(aggregate_id: &str) -> Result<String, CanonicalError> {
    let name = format!("{}{RECORD_SUFFIX}", segment(aggregate_id)?);
    Ok(format!("{RECORD_DIR}/{}", segment(&name)?))
}

/// The identifier of the one `library` aggregate of `library_id`: the library's own.
pub fn library_aggregate_id(library_id: &LibraryId) -> &str {
    library_id.as_str()
}

/// The UUID an object identifier `urn:uuid:<uuid>` names, or `None` for another form: the
/// suffix must be a UUID v4 in the lowercase canonical form of ADR 021.
pub fn object_uuid(object_id: &str) -> Option<&str> {
    object_id
        .strip_prefix(OBJECT_ID_PREFIX)
        .filter(|id| is_uuid_v4(id))
}
