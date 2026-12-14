//! Tasks API-F2.36 and API-F2.39 (API-S-039, ADR 042 Assumptions & Decision 11 amended
//! 2026-12-12): what the aggregate layout with the current-state sharded derived snapshot
//! costs, in time, object versions and shards written. The measurements run on the
//! filesystem backend the desktop host uses, in a directory of their own under the
//! temporary directory, which they remove. Each test is ignored by default and prints one
//! line per measurement; the walkthrough records the lines.
//!
//! ```text
//! cargo test -p filesquid-api --release --test performance_aggregate_profile --locked \
//!     -- --ignored --nocapture --test-threads 1
//! ```

#[path = "../support/aggregate_fixture.rs"]
mod fixture;

use filesquid_api::canonical::profile::SnapshotSync;
use filesquid_metadata::item::order_key_between;
use filesquid_ocfl::storage::FsBackend;
use fixture::*;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The files of the five measurements that share one library.
const FILES: u32 = 10_000;

/// The files of the rebuild measurement.
const REBUILD_FILES: u32 = 100_000;

/// The rig of the measurements.
type DiskRig = Rig<FsBackend>;

/// A measurement's own directory, removed when the measurement ends.
struct Scratch(PathBuf);

impl Scratch {
    /// A new directory named after the task, this process and `name`.
    fn new(name: &str) -> Self {
        let dir = format!("api-f2.39-measure-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(dir);
        // A run that crashed may have left a directory under a process ID now reused.
        match std::fs::remove_dir_all(&path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                panic!("could not clear the measurement directory: {error}")
            }
            _ => {}
        }
        std::fs::create_dir_all(&path).expect("scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("could not remove the measurement directory: {error}");
        }
    }
}

/// What one measured operation wrote.
struct Written {
    /// Versions of file objects and aggregate objects.
    objects: usize,
    /// Shard files written to `extensions/filesquid-snapshot/shards/`.
    shards: usize,
    /// How long the object versions took; the rest of the time is the snapshot's.
    objects_took: Duration,
    /// Whether the snapshot became stale.
    stale: bool,
    /// The code of the refusal when the snapshot update was refused.
    refused: Option<&'static str>,
}

/// What a snapshot sync that answered `result` wrote, after `objects` object versions.
fn written_sync(
    result: Result<SnapshotSync, ProfileError>,
    objects: usize,
    objects_took: Duration,
) -> Written {
    let refused = result.as_ref().err().map(ProfileError::code);
    let (shards, stale) = result
        .ok()
        .map_or((0, false), |s| (s.shards_written, s.stale));
    Written {
        objects,
        shards,
        objects_took,
        stale,
        refused,
    }
}

/// Bring the snapshot up to date with `changed` under `operation_id`; answer what the
/// object versions before it and the snapshot wrote.
fn finish(
    rig: &DiskRig,
    index: &LibraryIndex,
    (objects, started): (usize, Instant),
    changed: &BTreeSet<String>,
    operation_id: &str,
) -> Written {
    let objects_took = started.elapsed();
    let result = ready(
        rig.profile()
            .sync_snapshot(index, changed, &rig.guard(operation_id)),
    );
    written_sync(result, objects, objects_took)
}

/// Commit a file with a spread UUID v4 identifier (matching ADR 021 / ADR 042 Assumptions).
fn commit_spread_upload(
    rig: &DiskRig,
    index: &mut LibraryIndex,
    (n, name): (u32, &str),
    parent: &str,
    operation_id: &str,
) -> (FileId, BTreeSet<String>) {
    let file = FileId::new(spread_uuid(4, n)).expect("file id");
    let record = upload_record(&file, name, Some(parent), operation_id);
    let guard = rig.guard(operation_id);
    guard
        .checked_parent(index, file.as_str(), &EntryKind::File, Some(parent))
        .expect("parent allowed");
    let root = file_object_root(&file).expect("root");
    let area = StagingArea::new(&rig.staging, &format!("uploads/{root}")).expect("staging");
    let id = file_object_id(&file);
    let model = ChangeModel::new(&rig.root, &rig.leases, "desktop", &root, id, area);
    let meta = VersionMeta::new("2026-12-12T00:00:01Z").with_message(message(operation_id));
    let commit = commit_file_original(&model, &OwnerReadable, &file, &record, None, BYTES, meta);
    let receipt = ready(commit).expect("commit").expect("a version");
    let entry = Entry::of_file(file.as_str(), &record, &receipt.version.to_string());
    let changed = index.apply(entry);
    (file, changed)
}

/// Import `count` files into `parent` as one operation: every file object first, the
/// snapshot last.
fn import(rig: &DiskRig, index: &mut LibraryIndex, count: u32, parent: &str) -> Written {
    let started = Instant::now();
    let mut changed = BTreeSet::new();
    for n in 0..count {
        let name = format!("file-{n}.jpg");
        let (_, ids) = commit_spread_upload(rig, index, (n, &name), parent, "op-import");
        changed.extend(ids);
    }
    finish(rig, index, (count as usize, started), &changed, "op-import")
}

/// Write `item` under `operation_id` without the snapshot; answer the changed identifiers.
fn commit(
    rig: &DiskRig,
    index: &mut LibraryIndex,
    item: &ItemRecord,
    operation_id: &str,
) -> BTreeSet<String> {
    let options = CommitOptions {
        message: Some(message(operation_id)),
        ..CommitOptions::default()
    };
    let guard = rig.guard(operation_id);
    let receipt = ready(rig.profile().commit_item(index, item, &options, &guard))
        .expect("commit")
        .expect("a version");
    index.apply(item.entry(&receipt.version.to_string()))
}

/// Write one record and the snapshot, as one operation.
fn write_one(
    rig: &DiskRig,
    index: &mut LibraryIndex,
    item: &ItemRecord,
    operation_id: &str,
) -> Written {
    let started = Instant::now();
    let changed = commit(rig, index, item, operation_id);
    finish(rig, index, (1, started), &changed, operation_id)
}

/// The record of every imported file with the hidden flag set: read before the measurement
/// starts, so the measured time is the writes'.
fn hidden_items(rig: &DiskRig) -> Vec<ItemRecord> {
    let hidden = |n: u32| {
        let file = FileId::new(spread_uuid(4, n)).expect("file id");
        let mut record = file_record(rig, &file);
        record.item_mut().set_hidden(true);
        file_item(&file, record)
    };
    (0..FILES).map(hidden).collect()
}

/// Write `items`, one version each, then the snapshot once.
fn write_all(rig: &DiskRig, index: &mut LibraryIndex, items: &[ItemRecord]) -> Written {
    let started = Instant::now();
    let mut changed = BTreeSet::new();
    for item in items {
        changed.extend(commit(rig, index, item, "op-hide"));
    }
    finish(rig, index, (items.len(), started), &changed, "op-hide")
}

/// Run `operation` and print how long it took and what it wrote. Asserts no refusal or stale.
fn measured(what: &str, operation: impl FnOnce() -> Written) {
    let started = Instant::now();
    let written = operation();
    let took = started.elapsed();
    println!(
        "MEASURED {what}: {:.3} s ({:.3} s object versions, {:.3} s snapshot); {} object version(s); 0 snapshot version(s), {} shard(s) written",
        took.as_secs_f64(),
        written.objects_took.as_secs_f64(),
        took.saturating_sub(written.objects_took).as_secs_f64(),
        written.objects,
        written.shards,
    );
    assert!(
        written.refused.is_none(),
        "{what} was refused: {:?}",
        written.refused
    );
    assert!(!written.stale, "{what} marked snapshot stale");
}

/// A folder's record moved under `parent`.
fn moved(rig: &DiskRig, folder: &str, parent: &str) -> ItemRecord {
    let mut record = aggregate_record(rig, folder);
    record
        .item_mut()
        .set_parent_id(Some(parent))
        .expect("parent");
    ItemRecord::Aggregate(record)
}

/// The record of one file placed at a new position among its siblings.
fn placed(rig: &DiskRig, n: u32) -> ItemRecord {
    let file = FileId::new(spread_uuid(4, n)).expect("file id");
    let mut record = file_record(rig, &file);
    let key = order_key_between(None, None).expect("key");
    record.item_mut().set_order_key(Some(&key)).expect("order");
    file_item(&file, record)
}

/// A collection's record with the deleted state.
fn deleted_collection(rig: &DiskRig, collection: &str) -> ItemRecord {
    let mut record = aggregate_record(rig, collection);
    let item = record.item_mut();
    item.set_deleted(DELETED_AT, PURGE_AFTER).expect("deleted");
    ItemRecord::Aggregate(record)
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_ten_thousand_files_in_one_folder() {
    let scratch = Scratch::new("ten-thousand");
    let rig = Rig::on_disk(&scratch.0);
    let (mut index, _, folder, _) = organised(&rig);
    let other = uuid(1, 2);
    let winter = ItemRecord::Aggregate(aggregate(&other, TYPE_COLLECTION, "Winter", None));
    write_one(&rig, &mut index, &winter, "op-setup");
    measured("import of 10,000 files into one folder", || {
        import(&rig, &mut index, FILES, &folder)
    });
    measured("moving a folder of 10,000 files", || {
        let item = moved(&rig, &folder, &other);
        write_one(&rig, &mut index, &item, "op-move")
    });
    measured(
        "moving one item to a new position in a folder of 10,000",
        || {
            let item = placed(&rig, 5_000);
            write_one(&rig, &mut index, &item, "op-reorder")
        },
    );
    let hidden = hidden_items(&rig);
    measured("hiding 10,000 selected files", || {
        write_all(&rig, &mut index, &hidden)
    });
    measured("deleting a collection of 10,000 files", || {
        let item = deleted_collection(&rig, &other);
        write_one(&rig, &mut index, &item, "op-delete")
    });
    let last = spread_uuid(4, FILES - 1);
    assert_eq!(index.effective_deleted(&last), Some(deleted()));
    assert_eq!(index.home_collection(&last), Some(other.as_str()));
    assert_eq!(rig.versions(&format!("aggregates/{folder}")), 2);
    assert_eq!(rig.versions(&format!("files/{last}")), 2);
    let pending = ready(rig.profile().pending()).expect("pending");
    assert!(pending.is_empty(), "no operation may be left pending");
    println!("operations left pending: {}", pending.len());
}

/// Materialise `count` valid OCFL 1.1 file objects produced by `commit_file_original`
/// into `root_dir` for rebuild-measurement setup (before the rebuild timer starts).
fn import_objects(
    rig: &DiskRig,
    root_dir: &std::path::Path,
    index: &mut LibraryIndex,
    count: u32,
    parent: &str,
) {
    const SETUP_WORKERS: u32 = 8;
    let base = &*index;
    let chunk = count.div_ceil(SETUP_WORKERS).max(1);
    let entries: Vec<Entry> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for w in 0..SETUP_WORKERS {
            let start = w * chunk;
            let end = (start + chunk).min(count);
            if start >= end {
                continue;
            }
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity((end - start) as usize);
                for n in start..end {
                    let name = format!("file-{n}.jpg");
                    let file = FileId::new(spread_uuid(4, n)).expect("file id");
                    let record = upload_record(&file, &name, Some(parent), "op-import");
                    rig.guard("op-import")
                        .checked_parent(base, file.as_str(), &EntryKind::File, Some(parent))
                        .expect("parent allowed");
                    let mem_root = MemoryBackend::new();
                    let mem_stage = MemoryBackend::new();
                    let leases = LeaseStore::new(
                        MemoryBackend::new(),
                        "leases",
                        SystemClock,
                        LeaseConfig::default(),
                    )
                    .expect("leases");
                    let root = file_object_root(&file).expect("root");
                    let area = StagingArea::new(&mem_stage, "up").expect("staging");
                    let id = file_object_id(&file);
                    let model = ChangeModel::new(&mem_root, &leases, "desktop", &root, id, area);
                    let meta =
                        VersionMeta::new("2026-12-12T00:00:01Z").with_message(message("op-import"));
                    let commit = commit_file_original(
                        &model,
                        &OwnerReadable,
                        &file,
                        &record,
                        None,
                        BYTES,
                        meta,
                    );
                    let receipt = ready(commit).expect("commit").expect("a version");
                    for (key, bytes) in Rig::dump(&mem_root) {
                        let dest = root_dir.join(&key);
                        if let Some(dir) = dest.parent() {
                            std::fs::create_dir_all(dir).expect("mkdir");
                        }
                        std::fs::write(&dest, &bytes).expect("write");
                    }
                    local.push(Entry::of_file(
                        file.as_str(),
                        &record,
                        &receipt.version.to_string(),
                    ));
                }
                local
            }));
        }
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("setup worker"))
            .collect()
    });
    for entry in entries {
        index.apply(entry);
    }
}

/// Rebuild the snapshot of `rig` after `extensions/filesquid-snapshot/` was deleted.
fn measure_rebuild(rig: &DiskRig, scratch: &Scratch, what: &str) {
    let snapshot = scratch
        .0
        .join("root")
        .join("extensions")
        .join("filesquid-snapshot");
    std::fs::remove_dir_all(snapshot).expect("delete the snapshot");
    measured(what, || {
        let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild")));
        let refused = rebuilt.as_ref().err().map(ProfileError::code);
        let (shards, stale) = rebuilt
            .ok()
            .map_or((0, false), |r| (r.shards_written, r.stale));
        Written {
            objects: 0,
            shards,
            objects_took: Duration::ZERO,
            stale,
            refused,
        }
    });
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_a_snapshot_rebuild_of_a_library_of_10_000_files() {
    let scratch = Scratch::new("rebuild-10k");
    let rig = Rig::on_disk(&scratch.0);
    let (mut index, _, folder, _) = organised(&rig);
    import_objects(&rig, &scratch.0.join("root"), &mut index, FILES, &folder);
    measure_rebuild(
        &rig,
        &scratch,
        "snapshot rebuild of a library of 10,000 files",
    );
    assert_eq!(
        rig.snapshot_entities(),
        index.derived_entities().expect("entities")
    );
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_a_snapshot_rebuild_of_a_library_of_100_000_files() {
    let scratch = Scratch::new("rebuild-100k");
    let rig = Rig::on_disk(&scratch.0);
    let (mut index, _, folder, _) = organised(&rig);
    let started = Instant::now();
    import_objects(
        &rig,
        &scratch.0.join("root"),
        &mut index,
        REBUILD_FILES,
        &folder,
    );
    let setup = started.elapsed().as_secs_f64();
    println!("setup: 100,000 file object versions in {setup:.3} s");
    measure_rebuild(
        &rig,
        &scratch,
        "snapshot rebuild of a library of 100,000 files",
    );
    let snap = ready(rig.profile().read_derived())
        .expect("read")
        .expect("complete snapshot");
    assert_eq!(snap.manifest.entities, index.len());
    assert_eq!(snap.entities, index.derived_entities().expect("entities"));
}
