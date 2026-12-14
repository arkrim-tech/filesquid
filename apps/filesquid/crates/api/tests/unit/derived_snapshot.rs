//! Task API-F2.39 (API-S-039 **Derived snapshot**, ADR 042 Decision 11 as amended
//! 2026-12-12): the derived snapshot as one current state under
//! `extensions/filesquid-snapshot/`, outside OCFL versioning.

#[path = "../support/aggregate_fixture.rs"]
mod fixture;

use filesquid_api::canonical::derived::{
    shard_key, shard_prefix, SnapshotBounds, SnapshotManifest, SnapshotState, MAX_CAS_ATTEMPTS,
    MAX_ENTITY_LINE_BYTES, MAX_SHARDS, MAX_SHARD_BYTES, MAX_SNAPSHOT_ENTITIES,
    SNAPSHOT_DESCRIPTION, SNAPSHOT_DESCRIPTION_KEY, SNAPSHOT_EXTENSION_DIR, SNAPSHOT_MANIFEST_KEY,
    SNAPSHOT_SCHEMA,
};
use filesquid_api::canonical::refusal::{SNAPSHOT_STALE, STALE_OPERATION};
use filesquid_ocfl::storage::{
    ByteRange, CompletedPart, DirEntries, ListPage, ObjectMeta, Precondition, StorageError,
    UploadId,
};
use filesquid_ocfl::validate::validate_storage_root;
use fixture::*;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

struct CasConflict {
    target: String,
    remaining: usize,
    concurrent: Option<(String, Vec<u8>)>,
}

/// A wrapper backend that counts writes and deletes and can inject CAS conflicts or
/// mid-update crashes on targeted keys.
struct CountingBackend {
    inner: MemoryBackend,
    puts: Mutex<Vec<String>>,
    put_ifs: Mutex<Vec<String>>,
    deletes: Mutex<Vec<String>>,
    multiparts: Mutex<Vec<String>>,
    shard_reads: Mutex<Vec<String>>,
    fail_put_if_prefix: Mutex<Option<(String, usize, StorageError)>>,
    cas_conflicts_remaining: Mutex<Option<CasConflict>>,
    put_if_seen: AtomicUsize,
}

impl CountingBackend {
    fn empty() -> Self {
        Self {
            inner: MemoryBackend::new(),
            puts: Mutex::new(Vec::new()),
            put_ifs: Mutex::new(Vec::new()),
            deletes: Mutex::new(Vec::new()),
            multiparts: Mutex::new(Vec::new()),
            shard_reads: Mutex::new(Vec::new()),
            fail_put_if_prefix: Mutex::new(None),
            cas_conflicts_remaining: Mutex::new(None),
            put_if_seen: AtomicUsize::new(0),
        }
    }

    fn new() -> Self {
        let backend = Self::empty();
        ready(create_storage_root(&backend.inner)).expect("root");
        backend
    }

    fn clear_counts(&self) {
        self.puts.lock().unwrap().clear();
        self.put_ifs.lock().unwrap().clear();
        self.deletes.lock().unwrap().clear();
        self.multiparts.lock().unwrap().clear();
        self.shard_reads.lock().unwrap().clear();
    }

    fn shard_read_count(&self) -> usize {
        self.shard_reads.lock().unwrap().len()
    }

    fn shard_writes(&self) -> Vec<String> {
        self.put_ifs
            .lock()
            .unwrap()
            .iter()
            .filter(|k| k.starts_with("extensions/filesquid-snapshot/shards/"))
            .cloned()
            .collect()
    }

    fn ocfl_mutations(&self) -> Vec<String> {
        let is_ocfl = |k: &&String| k.starts_with("aggregates/") || k.starts_with("files/");
        let mut out: Vec<String> = self
            .puts
            .lock()
            .unwrap()
            .iter()
            .filter(is_ocfl)
            .cloned()
            .collect();
        out.extend(self.put_ifs.lock().unwrap().iter().filter(is_ocfl).cloned());
        out.extend(self.deletes.lock().unwrap().iter().filter(is_ocfl).cloned());
        out.extend(
            self.multiparts
                .lock()
                .unwrap()
                .iter()
                .filter(is_ocfl)
                .cloned(),
        );
        out
    }

    /// Inject a failure on the `nth` (0-indexed) `put_if` whose key starts with `prefix`.
    fn fail_on_nth_put_if(&self, prefix: &str, nth: usize, error: StorageError) {
        self.put_if_seen.store(0, Ordering::SeqCst);
        *self.fail_put_if_prefix.lock().unwrap() = Some((prefix.to_string(), nth, error));
    }

    /// Inject `count` CAS conflicts on `key`; optionally write `concurrent_bytes` on the first
    /// conflict to simulate a concurrent writer updating the shard.
    fn inject_cas_conflicts(&self, key: &str, count: usize, concurrent_bytes: Option<Vec<u8>>) {
        *self.cas_conflicts_remaining.lock().unwrap() = Some(CasConflict {
            target: key.to_string(),
            remaining: count,
            concurrent: concurrent_bytes.map(|b| (key.to_string(), b)),
        });
    }
}

impl StorageBackend for CountingBackend {
    async fn check_hierarchy(&self, prefix: &str) -> Result<(), StorageError> {
        self.inner.check_hierarchy(prefix).await
    }

    async fn check_hierarchy_level(
        &self,
        prefix: &str,
        max_entries: usize,
    ) -> Result<(), StorageError> {
        self.inner.check_hierarchy_level(prefix, max_entries).await
    }

    async fn list_dir(&self, prefix: &str, max_entries: usize) -> Result<DirEntries, StorageError> {
        self.inner.list_dir(prefix, max_entries).await
    }

    async fn put(&self, key: &StorageKey, bytes: &[u8]) -> Result<ObjectMeta, StorageError> {
        self.puts.lock().unwrap().push(key.as_str().to_string());
        self.inner.put(key, bytes).await
    }

    async fn put_if(
        &self,
        key: &StorageKey,
        bytes: &[u8],
        precondition: &Precondition,
    ) -> Result<ObjectMeta, StorageError> {
        let k = key.as_str().to_string();
        {
            let mut fail = self.fail_put_if_prefix.lock().unwrap();
            if let Some((prefix, nth, _)) = fail.as_ref() {
                if k.starts_with(prefix) {
                    let seen = self.put_if_seen.fetch_add(1, Ordering::SeqCst);
                    if seen == *nth {
                        let (_, _, err) = fail.take().unwrap();
                        return Err(err);
                    }
                }
            }
        }
        let injected = {
            let mut conflict = self.cas_conflicts_remaining.lock().unwrap();
            if let Some(c) = conflict.as_mut() {
                if c.target == k && c.remaining > 0 {
                    c.remaining -= 1;
                    Some(c.concurrent.take())
                } else {
                    None
                }
            } else {
                None
            }
        };
        if let Some(concurrent) = injected {
            if let Some((ck, cbytes)) = concurrent {
                let ckey = StorageKey::new(&ck).unwrap();
                self.inner.put(&ckey, &cbytes).await?;
            }
            return Err(StorageError::PreconditionFailed { key: k });
        }
        self.put_ifs.lock().unwrap().push(k);
        self.inner.put_if(key, bytes, precondition).await
    }

    async fn get_range(&self, key: &StorageKey, range: ByteRange) -> Result<Vec<u8>, StorageError> {
        if key
            .as_str()
            .starts_with("extensions/filesquid-snapshot/shards/")
        {
            self.shard_reads
                .lock()
                .unwrap()
                .push(key.as_str().to_string());
        }
        self.inner.get_range(key, range).await
    }

    async fn head(&self, key: &StorageKey) -> Result<ObjectMeta, StorageError> {
        if key
            .as_str()
            .starts_with("extensions/filesquid-snapshot/shards/")
        {
            self.shard_reads
                .lock()
                .unwrap()
                .push(key.as_str().to_string());
        }
        self.inner.head(key).await
    }

    async fn exists(&self, key: &StorageKey) -> Result<bool, StorageError> {
        self.inner.exists(key).await
    }

    async fn list(
        &self,
        prefix: &str,
        start_after: Option<&StorageKey>,
        limit: usize,
    ) -> Result<ListPage, StorageError> {
        self.inner.list(prefix, start_after, limit).await
    }

    async fn delete(&self, key: &StorageKey) -> Result<(), StorageError> {
        self.deletes.lock().unwrap().push(key.as_str().to_string());
        self.inner.delete(key).await
    }

    async fn create_multipart(&self, key: &StorageKey) -> Result<UploadId, StorageError> {
        self.multiparts
            .lock()
            .unwrap()
            .push(key.as_str().to_string());
        self.inner.create_multipart(key).await
    }

    async fn upload_part(
        &self,
        upload: &UploadId,
        part_number: u32,
        bytes: &[u8],
    ) -> Result<CompletedPart, StorageError> {
        self.inner.upload_part(upload, part_number, bytes).await
    }

    async fn complete_multipart(
        &self,
        upload: &UploadId,
        parts: &[CompletedPart],
        precondition: Option<&Precondition>,
    ) -> Result<ObjectMeta, StorageError> {
        self.inner
            .complete_multipart(upload, parts, precondition)
            .await
    }

    async fn abort_multipart(&self, upload: &UploadId) -> Result<(), StorageError> {
        self.inner.abort_multipart(upload).await
    }
}

fn counting_rig() -> Rig<CountingBackend> {
    let leases = LeaseStore::new(
        CountingBackend::empty(),
        "leases",
        SystemClock,
        LeaseConfig::default(),
    )
    .expect("leases");
    Rig {
        root: CountingBackend::new(),
        staging: CountingBackend::empty(),
        leases,
        journal: Recorded::default(),
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("mkdir");
    for entry in std::fs::read_dir(src).expect("readdir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target);
        } else {
            std::fs::copy(&path, &target).expect("copy");
        }
    }
}

#[test]
fn named_constants_match_srs_bounds() {
    assert_eq!(SNAPSHOT_SCHEMA, "filesquid.snapshot.v3");
    assert_eq!(MAX_SHARDS, 4_096);
    assert_eq!(MAX_ENTITY_LINE_BYTES, 16 * 1024);
    assert_eq!(MAX_SHARD_BYTES, 4 * 1024 * 1024);
    assert_eq!(MAX_CAS_ATTEMPTS, 8);
    assert_eq!(MAX_SNAPSHOT_ENTITIES, 1_000_000);
    assert_eq!(SNAPSHOT_EXTENSION_DIR, "extensions/filesquid-snapshot");
    assert_eq!(
        SNAPSHOT_MANIFEST_KEY,
        "extensions/filesquid-snapshot/snapshot.json"
    );
    assert_eq!(SNAPSHOT_DESCRIPTION_KEY, "filesquid-snapshot.md");
    assert_eq!(shard_prefix(LIB).unwrap(), "0b0");
    assert_eq!(
        shard_key(LIB).unwrap(),
        "extensions/filesquid-snapshot/shards/0b0.jsonl"
    );
}

#[test]
fn new_library_has_current_state_snapshot_outside_ocfl_and_no_snapshot_object() {
    let rig = Rig::new();
    let _index = rig.library();
    assert!(!ready(
        rig.root
            .exists(&StorageKey::new("snapshot/0=ocfl_object_1.1").unwrap())
    )
    .unwrap());
    let stored = Rig::dump(&rig.root);
    assert!(stored.keys().all(|k| !k.starts_with("snapshot/")));
    assert_eq!(
        stored.get(SNAPSHOT_DESCRIPTION_KEY).map(Vec::as_slice),
        Some(SNAPSHOT_DESCRIPTION.as_bytes())
    );
    let manifest_bytes = stored.get(SNAPSHOT_MANIFEST_KEY).expect("manifest");
    let manifest: SnapshotManifest = serde_json::from_slice(manifest_bytes).expect("manifest json");
    assert_eq!(manifest.schema, SNAPSHOT_SCHEMA);
    assert_eq!(manifest.library_id, LIB);
    assert_eq!(manifest.entities, 1);
    assert_eq!(manifest.shards, 1);
    assert_eq!(manifest.state, SnapshotState::Complete);
    assert_eq!(manifest.operation_id, None);
    let shard = stored.get(&shard_key(LIB).unwrap()).expect("library shard");
    let lines: Vec<&str> = std::str::from_utf8(shard).unwrap().lines().collect();
    assert_eq!(lines.len(), 1);
    let entity: DerivedEntity = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(entity.id(), LIB);
}

#[test]
fn storage_root_and_recursive_copy_validate_as_ocfl_1_1_and_rebuild_identically() {
    let dir = std::env::temp_dir().join(format!("api-f2-39-fs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rig = Rig::on_disk(&dir.join("orig"));
    let (mut index, _, folder, _) = organised(&rig);
    upload(&rig, &mut index, 1, "photo.jpg", &folder);
    let report = ready(validate_storage_root(&rig.root)).unwrap();
    assert!(report.errors().is_empty(), "{:?}", report.errors());
    let orig_snapshot = ready(rig.profile().read_derived())
        .unwrap()
        .expect("snapshot");

    let copy_dir = dir.join("copy");
    copy_dir_recursive(&dir.join("orig").join("root"), &copy_dir.join("root"));
    let copy_root = FsBackend::new(copy_dir.join("root"), copy_dir.join("scratch")).unwrap();
    let copy_report = ready(validate_storage_root(&copy_root)).unwrap();
    assert!(
        copy_report.errors().is_empty(),
        "{:?}",
        copy_report.errors()
    );

    std::fs::remove_dir_all(
        copy_dir
            .join("root")
            .join("extensions")
            .join("filesquid-snapshot"),
    )
    .unwrap();
    let copy_rig = Rig {
        root: copy_root,
        staging: FsBackend::new(copy_dir.join("staging"), copy_dir.join("staging-s")).unwrap(),
        leases: LeaseStore::new(
            FsBackend::new(copy_dir.join("leases"), copy_dir.join("leases-s")).unwrap(),
            "leases",
            SystemClock,
            LeaseConfig::default(),
        )
        .unwrap(),
        journal: Recorded::default(),
    };
    assert!(ready(copy_rig.profile().read_derived()).unwrap().is_none());
    let rebuilt = ready(
        copy_rig
            .profile()
            .rebuild_snapshot(&copy_rig.guard("op-rebuild")),
    )
    .unwrap();
    assert!(rebuilt.disagreed);
    let copy_snapshot = ready(copy_rig.profile().read_derived())
        .unwrap()
        .expect("rebuilt");
    assert_eq!(copy_snapshot, orig_snapshot);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn single_object_command_rewrites_one_shard_and_sixty_commands_succeed_without_ocfl_mutation() {
    let rig = counting_rig();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);

    rig.root.clear_counts();
    let mut rec = file_record(&rig, &file);
    rec.item_mut().set_hidden(true);
    write_ok(&rig, &mut index, &file_item(&file, rec), "op-hide-1");
    assert_eq!(
        rig.root.shard_writes(),
        vec![shard_key(file.as_str()).unwrap()]
    );

    // Sixty commands on one library all succeed and leave no file over its bound.
    for n in 0..60u32 {
        let mut rec = file_record(&rig, &file);
        rec.item_mut().set_hidden(n % 2 == 1);
        write_ok(
            &rig,
            &mut index,
            &file_item(&file, rec),
            &format!("op-60-{n}"),
        );
    }
    let stored = Rig::dump(&rig.root);
    for (k, v) in &stored {
        if k.starts_with("extensions/filesquid-snapshot/") {
            assert!(v.len() <= MAX_SHARD_BYTES, "{k} exceeded bound");
        }
    }

    // Snapshot rebuild never deletes or rewrites inside any OCFL object.
    rig.root.clear_counts();
    rig.delete_prefix("extensions/filesquid-snapshot/");
    rig.root.clear_counts();
    let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild"))).unwrap();
    assert!(rebuilt.disagreed);
    assert!(
        rig.root.ocfl_mutations().is_empty(),
        "snapshot rebuild touched OCFL objects: {:?}",
        rig.root.ocfl_mutations()
    );
}

#[test]
fn cas_conflict_rebases_concurrent_shard_and_reports_conflict_after_eighth_failure() {
    let rig = counting_rig();
    let (mut index, collection, _, _) = organised(&rig);
    // Two folders with the same 3-hex-digit prefix ("000") so they share shard 000.jsonl.
    let f1 = uuid(0x0000_000a, 1);
    let f2 = uuid(0x0000_000a, 2);
    let rec2 = aggregate(&f2, TYPE_FOLDER, "Concurrent", Some(&collection));
    // Commit f2 as another writer so its shard line exists.
    let mut other_index = index.clone();
    write_ok(
        &rig,
        &mut other_index,
        &ItemRecord::Aggregate(rec2),
        "op-other",
    );
    let shard_k = shard_key(&f1).unwrap();
    let concurrent_bytes = ready(read_verified(
        &rig.root,
        &StorageKey::new(&shard_k).unwrap(),
        MAX_SHARD_BYTES as u64,
    ))
    .unwrap();

    // Remove f2 from shard temporarily and inject a 1-time CAS conflict that restores f2 right before our write.
    ready(rig.root.delete(&StorageKey::new(&shard_k).unwrap())).unwrap();
    rig.root
        .inject_cas_conflicts(&shard_k, 1, Some(concurrent_bytes));
    let rec1 = aggregate(&f1, TYPE_FOLDER, "Mine", Some(&collection));
    write_ok(&rig, &mut index, &ItemRecord::Aggregate(rec1), "op-mine");
    let snap = ready(rig.profile().read_derived()).unwrap().unwrap();
    assert!(snap.entities.contains_key(&f1));
    assert!(snap.entities.contains_key(&f2));

    // Eight consecutive CAS failures report conflict and leave the operation pending.
    let f3 = uuid(0x0000_000a, 3);
    let rec3 = aggregate(&f3, TYPE_FOLDER, "Blocked", Some(&collection));
    rig.root
        .inject_cas_conflicts(&shard_k, MAX_CAS_ATTEMPTS, None);
    let err = write(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(rec3),
        "op-conflict",
    )
    .unwrap_err();
    assert_eq!(err.kind(), "conflict");
    let pending = ready(rig.profile().pending()).unwrap();
    assert!(pending
        .iter()
        .any(|p| p.operation_id.as_deref() == Some("op-conflict")));
}

#[test]
fn mid_update_crash_leaves_updating_manifest_and_resumes_cleanly() {
    let rig = counting_rig();
    let (mut index, collection, _, _) = organised(&rig);
    // Create two folders in distinct shards ("111" and "222").
    let f1 = "11100000-0000-4000-8000-000000000001".to_string();
    let f2 = "22200000-0000-4000-8000-000000000002".to_string();
    let options = CommitOptions {
        message: Some(message("op-multi")),
        ..CommitOptions::default()
    };
    let guard = rig.guard("op-multi");
    let mut changed = BTreeSet::new();
    for (id, title) in [(&f1, "One"), (&f2, "Two")] {
        let item = ItemRecord::Aggregate(aggregate(id, TYPE_FOLDER, title, Some(&collection)));
        let receipt = ready(rig.profile().commit_item(&index, &item, &options, &guard))
            .unwrap()
            .unwrap();
        changed.extend(index.apply(item.entry(&receipt.version.to_string())));
    }
    // Fail on the 2nd shard write (index 1).
    rig.root.fail_on_nth_put_if(
        "extensions/filesquid-snapshot/shards/",
        1,
        StorageError::Io {
            key: "shard".into(),
            kind: std::io::ErrorKind::Other,
            message: "simulated crash".into(),
        },
    );
    let err = ready(rig.profile().sync_snapshot(&index, &changed, &guard)).unwrap_err();
    assert_eq!(err.kind(), "unavailable");

    // Manifest is updating with op-multi; non-resuming reader treats it as absent.
    let raw_manifest: SnapshotManifest = serde_json::from_slice(
        &ready(read_verified(
            &rig.root,
            &StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap(),
            16 * 1024,
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(raw_manifest.state, SnapshotState::Updating);
    assert_eq!(raw_manifest.operation_id.as_deref(), Some("op-multi"));
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());

    // A different operation must NOT finalize op-multi's updating manifest.
    let f3 = "33300000-0000-4000-8000-000000000003".to_string();
    let other_item = ItemRecord::Aggregate(aggregate(&f3, TYPE_FOLDER, "Other", Some(&collection)));
    let mut other_index = index.clone();
    let err = write(&rig, &mut other_index, &other_item, "op-other").unwrap_err();
    assert_eq!(err.kind(), "conflict");

    // Resume writes remaining shard and marks manifest complete; second resume does nothing.
    let resumed = ready(rig.profile().resume(&rig.guard("op-resume"))).unwrap();
    assert!(!resumed.is_empty());
    let snap = ready(rig.profile().read_derived())
        .unwrap()
        .expect("complete");
    assert_eq!(snap.manifest.state, SnapshotState::Complete);
    assert!(snap.entities.contains_key(&f1));
    assert!(snap.entities.contains_key(&f2));
    assert!(snap.entities.contains_key(&f3));
    assert!(ready(rig.profile().resume(&rig.guard("op-resume-2")))
        .unwrap()
        .is_empty());
}

#[test]
fn shard_over_bound_marks_manifest_stale_without_refusing_command() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    // Bound fits the existing shard so it is readable, but adding another folder in the same
    // shard prefix overflows the shard directly (without hitting the corrupt-shard path).
    let existing_key = StorageKey::new(&shard_key(&collection).unwrap()).unwrap();
    let existing_len = ready(read_verified(&rig.root, &existing_key, 16 * 1024))
        .unwrap()
        .len();
    let mut profile = rig.profile();
    profile.bounds = SnapshotBounds {
        max_shard_bytes: existing_len + 32,
        ..SnapshotBounds::DEFAULT
    };
    let f1 = uuid(1, 99);
    let item = ItemRecord::Aggregate(aggregate(&f1, TYPE_FOLDER, "Overflow", Some(&collection)));
    let options = CommitOptions {
        message: Some(message("op-overflow")),
        ..CommitOptions::default()
    };
    rig.journal.take();
    let receipt = ready(profile.write_item(&mut index, &item, &options, &rig.guard("op-overflow")))
        .expect("must not refuse command")
        .expect("object version committed");
    assert_eq!(receipt.version.to_string(), "v1");
    let raw_manifest: SnapshotManifest = serde_json::from_slice(
        &ready(read_verified(
            &rig.root,
            &StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap(),
            16 * 1024,
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(raw_manifest.state, SnapshotState::Stale);
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    let entries = rig.journal.take();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].operation, STALE_OPERATION);
    assert_eq!(entries[0].error_code.as_deref(), Some(SNAPSHOT_STALE));
}

#[test]
fn entity_limit_refuses_next_create_before_staging() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    let before = Rig::dump(&rig.root);
    let mut profile = rig.profile();
    profile.bounds = SnapshotBounds {
        max_entities: index.len(),
        ..SnapshotBounds::DEFAULT
    };
    rig.journal.take();
    let extra = aggregate(&uuid(2, 99), TYPE_FOLDER, "OneTooMany", Some(&collection));
    let err = ready(profile.write_item(
        &mut index,
        &ItemRecord::Aggregate(extra),
        &CommitOptions::default(),
        &rig.guard("op-limit"),
    ))
    .unwrap_err();
    assert!(matches!(err, ProfileError::EntityLimit));
    assert_eq!(Rig::dump(&rig.root), before);
    assert!(Rig::dump(&rig.staging).is_empty());
    assert_eq!(rig.journal.take().len(), 1);
}

#[test]
fn snapshot_object_beside_library_aggregate_is_refused_and_unchanged() {
    let rig = Rig::new();
    let _index = rig.library();
    let area = StagingArea::new(&rig.staging, "old/snap").unwrap();
    let model = ChangeModel::new(
        &rig.root,
        &rig.leases,
        "desktop",
        SNAPSHOT_ROOT,
        format!("urn:filesquid:snapshot:{LIB}"),
        area,
    );
    let mut delta = SnapshotDelta::default();
    delta.puts.insert("library.json".into(), b"{}".to_vec());
    ready(commit_snapshot(
        &model,
        &OwnerReadable,
        &delta,
        VersionMeta::new("2026-12-12T00:00:00Z"),
    ))
    .unwrap()
    .unwrap();
    let before = Rig::dump(&rig.root);
    rig.journal.take();
    let err = ready(rig.profile().check_layout(&rig.guard("op-open"))).unwrap_err();
    assert!(matches!(err, ProfileError::LayoutUnsupported));
    assert_eq!(err.kind(), "conflict");
    assert_eq!(err.code(), "library_layout_unsupported");
    assert_eq!(Rig::dump(&rig.root), before);
    assert_eq!(rig.journal.take().len(), 1);
}

#[test]
fn library_aggregate_keeps_namespaces_md_through_rebuild() {
    let rig = Rig::new();
    let _index = rig.library();
    let area = StagingArea::new(&rig.staging, "ns").unwrap();
    let agg_root = format!("aggregates/{LIB}");
    let model = ChangeModel::new(
        &rig.root,
        &rig.leases,
        "desktop",
        &agg_root,
        aggregate_object_id(LIB),
        area,
    );
    let mut delta = SnapshotDelta::default();
    delta.puts.insert(
        "metadata/namespaces.md".into(),
        b"ns: https://example.org/ns#\n".to_vec(),
    );
    ready(commit_snapshot(
        &model,
        &OwnerReadable,
        &delta,
        VersionMeta::new("2026-12-12T00:00:05Z"),
    ))
    .unwrap()
    .unwrap();
    rig.delete_prefix("extensions/filesquid-snapshot/");
    let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild"))).unwrap();
    assert!(rebuilt.disagreed);
    assert!(rig
        .head_paths(&format!("aggregates/{LIB}"))
        .contains(&"metadata/namespaces.md".to_string()));
}

#[test]
fn single_shard_crash_before_manifest_update_is_detected_and_repaired_by_resume() {
    let rig = counting_rig();
    let (mut index, collection, _, _) = organised(&rig);
    let f1 = "44400000-0000-4000-8000-000000000001".to_string();
    let item = ItemRecord::Aggregate(aggregate(
        &f1,
        TYPE_FOLDER,
        "CrashManifest",
        Some(&collection),
    ));
    // Fail the manifest write after the single shard write succeeds.
    rig.root.fail_on_nth_put_if(
        SNAPSHOT_MANIFEST_KEY,
        0,
        StorageError::Io {
            key: SNAPSHOT_MANIFEST_KEY.into(),
            kind: std::io::ErrorKind::Other,
            message: "simulated crash before manifest".into(),
        },
    );
    let err = write(&rig, &mut index, &item, "op-crash-manifest").unwrap_err();
    assert_eq!(err.kind(), "unavailable");
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    let pending = ready(rig.profile().pending()).unwrap();
    assert_eq!(pending.len(), 1);
    let resumed = ready(rig.profile().resume(&rig.guard("op-resume"))).unwrap();
    assert_eq!(resumed.len(), 1);
    let snap = ready(rig.profile().read_derived())
        .unwrap()
        .expect("repaired complete snapshot");
    assert_eq!(snap.manifest.entities, index.len());
    assert!(snap.entities.contains_key(&f1));
}

#[test]
fn over_limit_manifest_refuses_unread_without_reading_any_shard() {
    let rig = counting_rig();
    organised(&rig);
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    let over_limit = SnapshotManifest::new(
        LIB,
        MAX_SNAPSHOT_ENTITIES + 1,
        1,
        SnapshotState::Complete,
        None,
    )
    .encode()
    .unwrap();
    ready(rig.root.put(&manifest_key, &over_limit)).unwrap();
    rig.root.clear_counts();
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    assert_eq!(rig.root.shard_read_count(), 0);
    let pending = ready(rig.profile().pending()).unwrap();
    assert!(!pending.is_empty());
    assert_eq!(rig.root.shard_read_count(), 0);
}

#[test]
fn resume_preserves_stale_on_overflow_and_virtual_collection_member_count() {
    let rig = Rig::new();
    let (mut index, collection, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let mut vc = aggregate_record(&rig, &list);
    vc.set_members(vec![file.as_str().to_string()]).unwrap();
    write_ok(&rig, &mut index, &ItemRecord::Aggregate(vc), "op-vc");
    // Crash after renaming folder (leaving vc untouched in objects); resume must keep vc member_count = 1.
    let mut renamed = aggregate_record(&rig, &folder);
    renamed.set_title("Renamed").unwrap();
    ready(rig.profile().commit_item(
        &index,
        &ItemRecord::Aggregate(renamed),
        &CommitOptions {
            message: Some(message("op-crash-vc")),
            ..CommitOptions::default()
        },
        &rig.guard("op-crash-vc"),
    ))
    .unwrap()
    .unwrap();
    ready(rig.profile().resume(&rig.guard("op-resume-vc"))).unwrap();
    let DerivedEntity::Aggregate(vc_entity) = derived(&rig, &EntryKind::File, &list) else {
        panic!("expected aggregate entity");
    };
    assert_eq!(vc_entity.member_count, 1);

    // Resume encountering a shard overflow must keep manifest stale, not overwrite with complete.
    let existing_key = StorageKey::new(&shard_key(&collection).unwrap()).unwrap();
    let existing_len = ready(read_verified(&rig.root, &existing_key, 16 * 1024))
        .unwrap()
        .len();
    let extra = uuid(1, 77);
    let item = ItemRecord::Aggregate(aggregate(&extra, TYPE_FOLDER, "TooBig", Some(&collection)));
    ready(rig.profile().commit_item(
        &index,
        &item,
        &CommitOptions {
            message: Some(message("op-crash-overflow")),
            ..CommitOptions::default()
        },
        &rig.guard("op-crash-overflow"),
    ))
    .unwrap()
    .unwrap();
    let mut profile = rig.profile();
    profile.bounds = SnapshotBounds {
        max_shard_bytes: existing_len + 32,
        ..SnapshotBounds::DEFAULT
    };
    ready(profile.resume(&rig.guard("op-resume-overflow"))).unwrap();
    let raw: SnapshotManifest = serde_json::from_slice(
        &ready(read_verified(
            &rig.root,
            &StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap(),
            16 * 1024,
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(raw.state, SnapshotState::Stale);
}

#[test]
fn rebuild_discovers_more_than_one_page_of_object_roots() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    let page_size = filesquid_ocfl::read::MAX_OBJECT_ROOTS_PAGE;
    for n in 0..(page_size as u32 + 5) {
        let id = spread_uuid(7, n);
        let item = ItemRecord::Aggregate(aggregate(
            &id,
            TYPE_FOLDER,
            &format!("P{n}"),
            Some(&collection),
        ));
        let receipt = ready(rig.profile().commit_item(
            &index,
            &item,
            &CommitOptions::default(),
            &rig.guard("op-page"),
        ))
        .unwrap()
        .unwrap();
        index.apply(item.entry(&receipt.version.to_string()));
    }
    rig.delete_prefix("extensions/filesquid-snapshot/");
    let rebuilt = ready(
        rig.profile()
            .rebuild_snapshot(&rig.guard("op-rebuild-paged")),
    )
    .unwrap();
    assert!(rebuilt.disagreed);
    assert_eq!(rebuilt.index.len(), index.len());
    assert_eq!(rig.snapshot_entities().len(), index.len());
}

#[test]
fn stranded_updating_manifest_and_ownerless_updating_manifest_both_recover() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    // 1. Stranded `updating` manifest whose owner finished its shards, plus a foreign pending op.
    let stranded = SnapshotManifest::new(
        LIB,
        index.len(),
        2,
        SnapshotState::Updating,
        Some("op-stranded".into()),
    )
    .encode()
    .unwrap();
    ready(rig.root.put(&manifest_key, &stranded)).unwrap();
    let f1 = "55500000-0000-4000-8000-000000000001".to_string();
    let item = ItemRecord::Aggregate(aggregate(&f1, TYPE_FOLDER, "Foreign", Some(&collection)));
    let receipt = ready(rig.profile().commit_item(
        &index,
        &item,
        &CommitOptions {
            message: Some(message("op-foreign")),
            ..CommitOptions::default()
        },
        &rig.guard("op-foreign"),
    ))
    .unwrap()
    .unwrap();
    index.apply(item.entry(&receipt.version.to_string()));
    let resumed = ready(rig.profile().resume(&rig.guard("op-resume"))).unwrap();
    assert_eq!(resumed.len(), 2);
    assert_eq!(resumed[0].operation_id.as_deref(), Some("op-stranded"));
    assert_eq!(resumed[1].operation_id.as_deref(), Some("op-foreign"));
    let snap = ready(rig.profile().read_derived())
        .unwrap()
        .expect("complete after recovery");
    assert!(snap.entities.contains_key(&f1));

    // 2. Ownerless `updating` manifest is rejected as invalid and recovers cleanly via resume.
    let ownerless = SnapshotManifest::new(LIB, index.len(), 2, SnapshotState::Updating, None)
        .encode()
        .unwrap();
    ready(rig.root.put(&manifest_key, &ownerless)).unwrap();
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    ready(rig.profile().resume(&rig.guard("op-recover-ownerless"))).unwrap();
    let snap = ready(rig.profile().read_derived())
        .unwrap()
        .expect("recovered from ownerless updating");
    assert_eq!(snap.manifest.state, SnapshotState::Complete);
    assert_eq!(snap.manifest.entities, index.len());
}
