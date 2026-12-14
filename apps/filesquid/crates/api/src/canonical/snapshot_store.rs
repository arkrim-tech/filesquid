//! Conditional storage I/O for the current-state derived snapshot under
//! `extensions/filesquid-snapshot/` (API-S-039 **Derived snapshot**, ADR 042 Decision 11).
//!
//! Every function here reaches storage only through `StorageBackend` and never touches any
//! OCFL object. Every shard and manifest write uses [`StorageBackend::put_if`] with bounded
//! CAS retries (`SnapshotBounds::max_cas_attempts`, default 8).

use super::derived::{
    decode_shard, encode_shard, parse_shard_prefix, shard_key_for_prefix, DerivedEntity,
    SnapshotBounds, SnapshotManifest, SnapshotState, MAX_MANIFEST_BYTES, MAX_SHARDS,
    SNAPSHOT_DESCRIPTION, SNAPSHOT_DESCRIPTION_KEY, SNAPSHOT_MANIFEST_KEY, SNAPSHOT_SHARDS_PREFIX,
};
use super::hierarchy::LibraryIndex;
use super::objects::read_head_entry;
use super::refusal::ProfileError;
use super::CanonicalError;
use filesquid_ocfl::read::ReadError;
use filesquid_ocfl::storage::{
    ByteRange, ETag, Precondition, StorageBackend, StorageError, StorageKey, MAX_LIST_PAGE,
};
use std::collections::BTreeMap;

/// Maximum listing pages for `extensions/filesquid-snapshot/shards/` (`AGENTS.md` §22).
const MAX_SHARD_LIST_PAGES: usize = (MAX_SHARDS / MAX_LIST_PAGE) + 4;

/// A stored object read with its entity tag for conditional writes.
pub(crate) struct StoredBytes {
    pub(crate) bytes: Vec<u8>,
    pub(crate) etag: ETag,
}

/// Outcome of reading a bounded stored file: absent, oversized, or bytes + ETag.
pub(crate) enum BoundedRead {
    Absent,
    TooLarge(ETag),
    Present(StoredBytes),
}

/// Map a storage error to [`ProfileError`].
pub(crate) fn storage_err(err: StorageError) -> ProfileError {
    CanonicalError::from(ReadError::Storage(err)).into()
}

/// Parse a storage key or return [`ProfileError`].
pub(crate) fn parse_key(raw: &str) -> Result<StorageKey, ProfileError> {
    StorageKey::new(raw).map_err(storage_err)
}

/// Read `key` only when its `head` size is at most `max_bytes`. Never reads oversized bytes.
pub(crate) async fn read_bounded<B: StorageBackend>(
    backend: &B,
    key: &StorageKey,
    max_bytes: usize,
) -> Result<BoundedRead, ProfileError> {
    let meta = match backend.head(key).await {
        Ok(meta) => meta,
        Err(StorageError::NotFound { .. }) => return Ok(BoundedRead::Absent),
        Err(err) => return Err(storage_err(err)),
    };
    if meta.size > max_bytes as u64 {
        return Ok(BoundedRead::TooLarge(meta.etag));
    }
    if meta.size == 0 {
        return Ok(BoundedRead::Present(StoredBytes {
            bytes: Vec::new(),
            etag: meta.etag,
        }));
    }
    let range = ByteRange::new(0, meta.size).map_err(storage_err)?;
    let bytes = match backend.get_range(key, range).await {
        Ok(bytes) => bytes,
        Err(StorageError::NotFound { .. }) => return Ok(BoundedRead::Absent),
        Err(err) => return Err(storage_err(err)),
    };
    Ok(BoundedRead::Present(StoredBytes {
        bytes,
        etag: meta.etag,
    }))
}

/// Ensure the fixed plain-text description `filesquid-snapshot.md` exists in the root.
pub(crate) async fn ensure_description_file<B: StorageBackend>(
    backend: &B,
    bounds: SnapshotBounds,
) -> Result<(), ProfileError> {
    let key = parse_key(SNAPSHOT_DESCRIPTION_KEY)?;
    let expected = SNAPSHOT_DESCRIPTION.as_bytes();
    let max_attempts = bounds.effective().max_cas_attempts;
    for _ in 0..max_attempts {
        let precondition = match read_bounded(backend, &key, MAX_MANIFEST_BYTES).await? {
            BoundedRead::Present(stored) if stored.bytes == expected => return Ok(()),
            BoundedRead::Present(stored) => Precondition::IfMatch(stored.etag),
            BoundedRead::TooLarge(etag) => Precondition::IfMatch(etag),
            BoundedRead::Absent => Precondition::IfAbsent,
        };
        match backend.put_if(&key, expected, &precondition).await {
            Ok(_) => return Ok(()),
            Err(StorageError::PreconditionFailed { .. }) => continue,
            Err(err) => return Err(storage_err(err)),
        }
    }
    Err(CanonicalError::Conflict.into())
}

/// List every storage key under `extensions/filesquid-snapshot/shards/`, bounded.
/// Returns `Ok(None)` if the directory holds more than [`MAX_SHARDS`] keys.
pub(crate) async fn list_shard_keys<B: StorageBackend>(
    backend: &B,
) -> Result<Option<Vec<StorageKey>>, ProfileError> {
    let prefix = format!("{SNAPSHOT_SHARDS_PREFIX}/");
    let mut keys = Vec::new();
    let mut after: Option<StorageKey> = None;
    for _ in 0..MAX_SHARD_LIST_PAGES {
        let page = backend
            .list(&prefix, after.as_ref(), MAX_LIST_PAGE)
            .await
            .map_err(storage_err)?;
        keys.extend(page.keys);
        if keys.len() > MAX_SHARDS {
            return Ok(None);
        }
        match page.next {
            Some(next) => after = Some(next),
            None => return Ok(Some(keys)),
        }
    }
    Ok(None)
}

/// Outcome of reading the raw manifest: absent, present-but-invalid, or valid + ETag.
pub(crate) enum ManifestRead {
    Absent,
    Invalid,
    Valid(SnapshotManifest, ETag),
}

/// Read the raw manifest and distinguish absent from present-but-invalid (wrong library,
/// wrong schema, unreadable, oversized, or declaring more than `bounds.max_entities`).
pub(crate) async fn read_manifest_status<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
) -> Result<ManifestRead, ProfileError> {
    let key = parse_key(SNAPSHOT_MANIFEST_KEY)?;
    match read_bounded(backend, &key, MAX_MANIFEST_BYTES).await? {
        BoundedRead::Absent => Ok(ManifestRead::Absent),
        BoundedRead::TooLarge(_) => Ok(ManifestRead::Invalid),
        BoundedRead::Present(stored) => {
            match SnapshotManifest::decode_valid(&stored.bytes, library_id, bounds) {
                Some(m) => Ok(ManifestRead::Valid(m, stored.etag)),
                None => Ok(ManifestRead::Invalid),
            }
        }
    }
}

/// Read the raw manifest and its ETag (if present and valid for `library_id`).
pub(crate) async fn read_raw_manifest<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
) -> Result<Option<(SnapshotManifest, ETag)>, ProfileError> {
    match read_manifest_status(backend, library_id, bounds).await? {
        ManifestRead::Valid(m, etag) => Ok(Some((m, etag))),
        ManifestRead::Absent | ManifestRead::Invalid => Ok(None),
    }
}

/// Conditionally write a manifest computed by `build(current_manifest)` with CAS retries.
/// When `build` returns `None`, the write is aborted with [`CanonicalError::Conflict`].
pub(crate) async fn cas_try_write_manifest<B, F>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
    mut build: F,
) -> Result<(SnapshotManifest, ETag), ProfileError>
where
    B: StorageBackend,
    F: FnMut(Option<&SnapshotManifest>) -> Option<SnapshotManifest>,
{
    let key = parse_key(SNAPSHOT_MANIFEST_KEY)?;
    let eff = bounds.effective();
    for _ in 0..eff.max_cas_attempts {
        let (current, precondition) = match read_bounded(backend, &key, MAX_MANIFEST_BYTES).await? {
            BoundedRead::Absent => (None, Precondition::IfAbsent),
            BoundedRead::TooLarge(etag) => (None, Precondition::IfMatch(etag)),
            BoundedRead::Present(stored) => {
                let decoded = SnapshotManifest::decode_valid(&stored.bytes, library_id, eff);
                (decoded, Precondition::IfMatch(stored.etag))
            }
        };
        let Some(next) = build(current.as_ref()) else {
            return Err(CanonicalError::Conflict.into());
        };
        let bytes = next.encode()?;
        match backend.put_if(&key, &bytes, &precondition).await {
            Ok(meta) => return Ok((next, meta.etag)),
            Err(StorageError::PreconditionFailed { .. }) => continue,
            Err(err) => return Err(storage_err(err)),
        }
    }
    Err(CanonicalError::Conflict.into())
}

/// Conditionally write a manifest computed by `build(current_manifest)` with CAS retries.
/// Returns the new manifest and ETag on success, or [`CanonicalError::Conflict`] after
/// `bounds.max_cas_attempts` failed attempts.
pub(crate) async fn cas_write_manifest<B, F>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
    mut build: F,
) -> Result<(SnapshotManifest, ETag), ProfileError>
where
    B: StorageBackend,
    F: FnMut(Option<&SnapshotManifest>) -> SnapshotManifest,
{
    cas_try_write_manifest(backend, library_id, bounds, |cur| Some(build(cur))).await
}

/// Conditionally write `manifest` only if the stored manifest still has `expected_etag`.
pub(crate) async fn put_manifest_if_match<B: StorageBackend>(
    backend: &B,
    manifest: &SnapshotManifest,
    expected_etag: ETag,
) -> Result<ETag, ProfileError> {
    let key = parse_key(SNAPSHOT_MANIFEST_KEY)?;
    let bytes = manifest.encode()?;
    match backend
        .put_if(&key, &bytes, &Precondition::IfMatch(expected_etag))
        .await
    {
        Ok(meta) => Ok(meta.etag),
        Err(StorageError::PreconditionFailed { .. }) => Err(CanonicalError::Conflict.into()),
        Err(err) => Err(storage_err(err)),
    }
}

/// Verify that the stored manifest still has `expected_etag`; returns `Conflict` if changed.
pub(crate) async fn ensure_manifest_etag<B: StorageBackend>(
    backend: &B,
    expected_etag: &ETag,
) -> Result<(), ProfileError> {
    let key = parse_key(SNAPSHOT_MANIFEST_KEY)?;
    match backend.head(&key).await {
        Ok(meta) if meta.etag == *expected_etag => Ok(()),
        Ok(_) | Err(StorageError::NotFound { .. }) => Err(CanonicalError::Conflict.into()),
        Err(err) => Err(storage_err(err)),
    }
}

/// Outcome of conditionally updating one shard.
pub(crate) enum ShardWriteOutcome {
    /// The shard was already up to date (or written) with the given count deltas.
    Applied {
        written: bool,
        entity_delta: isize,
        shard_delta: isize,
    },
    /// The shard would exceed its size bound; nothing was written.
    Overflow,
    /// Stored shard was unreadable or corrupt; caller should fall back to rebuild.
    Corrupt,
}

/// Conditionally update the shard at `prefix` with the changed entity IDs `ids`, using
/// `index` on attempt 1 and re-deriving from object heads on CAS conflict retries.
pub(crate) async fn cas_update_shard<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    prefix: &str,
    ids: &[String],
    index: &LibraryIndex,
    bounds: SnapshotBounds,
) -> Result<ShardWriteOutcome, ProfileError> {
    let key = parse_key(&shard_key_for_prefix(prefix))?;
    let eff = bounds.effective();
    for attempt in 0..eff.max_cas_attempts {
        let (existing_bytes, mut entities, precondition) =
            match read_bounded(backend, &key, eff.max_shard_bytes).await? {
                BoundedRead::Absent => (Vec::new(), BTreeMap::new(), Precondition::IfAbsent),
                BoundedRead::TooLarge(_) => return Ok(ShardWriteOutcome::Corrupt),
                BoundedRead::Present(stored) => {
                    let Some(decoded) = decode_shard(prefix, library_id, &stored.bytes, eff) else {
                        return Ok(ShardWriteOutcome::Corrupt);
                    };
                    (stored.bytes, decoded, Precondition::IfMatch(stored.etag))
                }
            };
        let before_entities = entities.len();
        let before_non_empty = !entities.is_empty();
        if attempt == 0 {
            apply_from_index(&mut entities, index, ids);
        } else {
            apply_from_objects(backend, &mut entities, index, ids).await?;
        }
        let encoded = match encode_shard(&entities, eff)? {
            Ok(bytes) => bytes,
            Err(_) => return Ok(ShardWriteOutcome::Overflow),
        };
        if encoded == existing_bytes {
            return Ok(ShardWriteOutcome::Applied {
                written: false,
                entity_delta: 0,
                shard_delta: 0,
            });
        }
        match backend.put_if(&key, &encoded, &precondition).await {
            Ok(_) => {
                let entity_delta = entities.len() as isize - before_entities as isize;
                let shard_delta = usize::from(!entities.is_empty()) as isize
                    - usize::from(before_non_empty) as isize;
                return Ok(ShardWriteOutcome::Applied {
                    written: true,
                    entity_delta,
                    shard_delta,
                });
            }
            Err(StorageError::PreconditionFailed { .. }) => continue,
            Err(err) => return Err(storage_err(err)),
        }
    }
    Err(CanonicalError::Conflict.into())
}

/// Apply `ids` from `index` into `entities`. Pure.
fn apply_from_index(
    entities: &mut BTreeMap<String, DerivedEntity>,
    index: &LibraryIndex,
    ids: &[String],
) {
    for id in ids {
        match index.entity(id) {
            Some(entity) => {
                entities.insert(id.clone(), entity);
            }
            None => {
                entities.remove(id);
            }
        }
    }
}

/// Re-read each changed object's head from `backend`, update a local copy of `index`, and
/// apply the freshly derived entities into `entities` (for CAS rebase).
async fn apply_from_objects<B: StorageBackend>(
    backend: &B,
    entities: &mut BTreeMap<String, DerivedEntity>,
    index: &LibraryIndex,
    ids: &[String],
) -> Result<(), ProfileError> {
    let mut refreshed = index.clone();
    for id in ids {
        let hint = index.get(id).map(|e| &e.kind);
        match read_head_entry(backend, id, hint).await? {
            Some(entry) => {
                refreshed.apply(entry);
            }
            None => {
                refreshed.remove(id);
            }
        }
    }
    apply_from_index(entities, &refreshed, ids);
    Ok(())
}

/// Conditionally write a whole shard `bytes` at `prefix` during a rebuild, skipping the
/// write when the stored bytes already match.
pub(crate) async fn cas_write_rebuilt_shard<B: StorageBackend>(
    backend: &B,
    prefix: &str,
    bytes: &[u8],
    known_absent: bool,
    bounds: SnapshotBounds,
) -> Result<bool, ProfileError> {
    let key = parse_key(&shard_key_for_prefix(prefix))?;
    let eff = bounds.effective();
    for attempt in 0..eff.max_cas_attempts {
        let precondition = if attempt == 0 && known_absent {
            Precondition::IfAbsent
        } else {
            match read_bounded(backend, &key, eff.max_shard_bytes).await? {
                BoundedRead::Absent => Precondition::IfAbsent,
                BoundedRead::TooLarge(etag) => Precondition::IfMatch(etag),
                BoundedRead::Present(stored) if stored.bytes == bytes => return Ok(false),
                BoundedRead::Present(stored) => Precondition::IfMatch(stored.etag),
            }
        };
        match backend.put_if(&key, bytes, &precondition).await {
            Ok(_) => return Ok(true),
            Err(StorageError::PreconditionFailed { .. }) => continue,
            Err(err) => return Err(storage_err(err)),
        }
    }
    Err(CanonicalError::Conflict.into())
}

/// Read all readable shards into a map of decoded entities (used by `pending`/`resume`).
/// Returns an error if the shards directory holds more than [`MAX_SHARDS`] keys.
pub(crate) async fn read_readable_entities<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
) -> Result<BTreeMap<String, DerivedEntity>, ProfileError> {
    let eff = bounds.effective();
    let Some(keys) = list_shard_keys(backend).await? else {
        return Err(
            CanonicalError::Failed("snapshot shards directory holds too many keys".into()).into(),
        );
    };
    let mut entities = BTreeMap::new();
    for key in &keys {
        let Some(prefix) = parse_shard_prefix(key.as_str()) else {
            continue;
        };
        let BoundedRead::Present(stored) = read_bounded(backend, key, eff.max_shard_bytes).await?
        else {
            continue;
        };
        let Some(decoded) = decode_shard(prefix, library_id, &stored.bytes, eff) else {
            continue;
        };
        entities.extend(decoded);
    }
    Ok(entities)
}

/// Mark the manifest `stale` via CAS and return `Ok(())`.
pub(crate) async fn mark_manifest_stale<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
) -> Result<(), ProfileError> {
    let _ = cas_write_manifest(backend, library_id, bounds, |cur| {
        let (entities, shards) = cur.map_or((0, 0), |m| (m.entities, m.shards));
        SnapshotManifest::new(library_id, entities, shards, SnapshotState::Stale, None)
    })
    .await?;
    Ok(())
}

/// Read the complete derived snapshot, or `Ok(None)` when absent, not `complete`,
/// unreadable, oversized, of another library, of another schema, or inconsistent.
pub(crate) async fn read_complete_snapshot<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    bounds: SnapshotBounds,
) -> Result<Option<(SnapshotManifest, BTreeMap<String, DerivedEntity>)>, ProfileError> {
    let eff = bounds.effective();
    let Some((manifest, start_etag)) = read_raw_manifest(backend, library_id, eff).await? else {
        return Ok(None);
    };
    if manifest.state != SnapshotState::Complete {
        return Ok(None);
    }
    let Some(keys) = list_shard_keys(backend).await? else {
        return Ok(None);
    };
    let mut entities = BTreeMap::new();
    let mut non_empty_shards = 0usize;
    for key in &keys {
        let Some(prefix) = parse_shard_prefix(key.as_str()) else {
            return Ok(None);
        };
        let stored = match read_bounded(backend, key, eff.max_shard_bytes).await? {
            BoundedRead::Present(stored) => stored,
            BoundedRead::Absent => continue,
            BoundedRead::TooLarge(_) => return Ok(None),
        };
        let Some(decoded) = decode_shard(prefix, library_id, &stored.bytes, eff) else {
            return Ok(None);
        };
        if !decoded.is_empty() {
            non_empty_shards += 1;
        }
        if entities.len().saturating_add(decoded.len()) > eff.max_entities {
            return Ok(None);
        }
        entities.extend(decoded);
    }
    let library_ok =
        entities.is_empty() || matches!(entities.get(library_id), Some(DerivedEntity::Library(_)));
    if !library_ok || entities.len() != manifest.entities || non_empty_shards != manifest.shards {
        return Ok(None);
    }
    // Re-check manifest ETag after reading all shards to reject torn concurrent updates.
    if ensure_manifest_etag(backend, &start_etag).await.is_err() {
        return Ok(None);
    }
    Ok(Some((manifest, entities)))
}

/// Whether the stored snapshot already matches `wanted` (complete manifest, exact shards,
/// no extra keys, and matching description file).
pub(crate) async fn snapshot_matches<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    entity_count: usize,
    wanted: &BTreeMap<String, Vec<u8>>,
    bounds: SnapshotBounds,
) -> Result<bool, ProfileError> {
    let eff = bounds.effective();
    let desc_key = parse_key(SNAPSHOT_DESCRIPTION_KEY)?;
    let desc_ok = matches!(
        read_bounded(backend, &desc_key, MAX_MANIFEST_BYTES).await?,
        BoundedRead::Present(s) if s.bytes == SNAPSHOT_DESCRIPTION.as_bytes()
    );
    let Some((manifest, _)) = read_raw_manifest(backend, library_id, eff).await? else {
        return Ok(false);
    };
    if !desc_ok
        || manifest.state != SnapshotState::Complete
        || manifest.entities != entity_count
        || manifest.shards != wanted.len()
    {
        return Ok(false);
    }
    let Some(keys) = list_shard_keys(backend).await? else {
        return Ok(false);
    };
    let mut matched = 0usize;
    for key in &keys {
        let Some(prefix) = parse_shard_prefix(key.as_str()) else {
            return Ok(false);
        };
        let BoundedRead::Present(stored) = read_bounded(backend, key, eff.max_shard_bytes).await?
        else {
            return Ok(false);
        };
        match wanted.get(prefix) {
            Some(expected) if stored.bytes == *expected => matched += 1,
            None if stored.bytes.is_empty() => {}
            _ => return Ok(false),
        }
    }
    Ok(matched == wanted.len())
}

/// Delete a stored key if present (ignoring `NotFound`).
pub(crate) async fn delete_if_present<B: StorageBackend>(
    backend: &B,
    key: &StorageKey,
) -> Result<(), ProfileError> {
    match backend.delete(key).await {
        Ok(()) | Err(StorageError::NotFound { .. }) => Ok(()),
        Err(err) => Err(storage_err(err)),
    }
}
