//! Where an aggregate object lives in a library's storage root (API-S-039;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 1 and 9).
//!
//! - One **aggregate** object for the library itself and for each collection, folder and
//!   virtual collection at `aggregates/<aggregate-id>`, object identifier
//!   `urn:uuid:<aggregate-id>`. The library aggregate's identifier is the library's.
//! - An aggregate object holds only its record `metadata/<aggregate-uuid>.metadata.md`
//!   (the `filesquid-metadata` aggregate record, MD-S-015) and the history files each
//!   version binds under `provenance/`. It holds no content bytes.
//! - The **snapshot** object at `snapshot/` is identified as
//!   `urn:filesquid:snapshot:<library-id>`, so no two objects of a storage root share an
//!   identifier.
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

/// Prefix of the snapshot object's identifier; the library identifier follows it.
pub const SNAPSHOT_ID_PREFIX: &str = "urn:filesquid:snapshot:";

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

/// The OCFL object identifier of the derived snapshot of `library_id`:
/// `urn:filesquid:snapshot:<library-id>`. `urn:uuid:<library-id>` is the library aggregate's
/// identifier, and no two objects of a storage root share one (ADR 042 Decision 9). The
/// snapshot-only layout named its snapshot `urn:uuid:<library-id>`
/// ([`super::snapshot_object_id`]), which the commands still write until they move to this
/// layout (Task API-F2.37).
pub fn derived_snapshot_id(library_id: &LibraryId) -> String {
    format!("{SNAPSHOT_ID_PREFIX}{}", library_id.as_str())
}

/// The identifier of the one `library` aggregate of `library_id`: the library's own.
pub fn library_aggregate_id(library_id: &LibraryId) -> &str {
    library_id.as_str()
}

/// The library a snapshot object identified as `object_id` belongs to, or `None` when the
/// identifier is not of the form `urn:filesquid:snapshot:<library-id>` (the earlier layout
/// named its snapshot `urn:uuid:<library-id>`).
pub fn snapshot_library_of(object_id: &str) -> Option<String> {
    object_id
        .strip_prefix(SNAPSHOT_ID_PREFIX)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// The UUID an object identifier `urn:uuid:<uuid>` names, or `None` for another form: the
/// suffix must be a UUID v4 in the lowercase canonical form of ADR 021.
pub fn object_uuid(object_id: &str) -> Option<&str> {
    object_id
        .strip_prefix(OBJECT_ID_PREFIX)
        .filter(|id| is_uuid_v4(id))
}
