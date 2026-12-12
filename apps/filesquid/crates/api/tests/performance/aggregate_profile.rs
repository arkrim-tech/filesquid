//! Task API-F2.36 (API-S-039, ADR 042 Assumptions): what the aggregate layout costs, in time
//! and in versions written. The measurements run on the filesystem backend the desktop host
//! uses, in a directory of their own under the temporary directory, which they remove. The
//! in-memory backend lists every stored key for each listing, so it would measure itself.
//! Each test is ignored by default and prints one line per measurement; the walkthrough
//! records the lines.
//!
//! ```text
//! cargo test -p filesquid-api --release --test performance_aggregate_profile --locked \
//!     -- --ignored --nocapture --test-threads 1
//! ```

#[path = "../support/aggregate_fixture.rs"]
mod fixture;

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
        let dir = format!("api-f2.36-measure-{}-{name}", std::process::id());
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
    /// Versions of the derived snapshot.
    snapshot: usize,
    /// Entity files the snapshot version wrote.
    entities: usize,
    /// How long the object versions took; the rest of the time is the snapshot's.
    objects_took: Duration,
    /// The code of the refusal when the snapshot version was refused.
    refused: Option<&'static str>,
}

/// What a snapshot commit that answered `result` wrote, after `objects` object versions.
fn written(
    result: Result<Option<CommitReceipt>, ProfileError>,
    objects: usize,
    objects_took: Duration,
) -> Written {
    let refused = result.as_ref().err().map(ProfileError::code);
    let receipt = result.ok().flatten();
    Written {
        objects,
        snapshot: usize::from(receipt.is_some()),
        entities: receipt.map_or(0, |receipt| receipt.written.len()),
        objects_took,
        refused,
    }
}

/// Bring the snapshot up to date with `changed` under `operation_id`; answer what the
/// object versions before it and the snapshot version wrote.
fn finish(
    rig: &DiskRig,
    index: &LibraryIndex,
    (objects, started): (usize, Instant),
    changed: &BTreeSet<String>,
    operation_id: &str,
) -> Written {
    let objects_took = started.elapsed();
    let stamp = rig.guard(operation_id).stamp(None);
    let result = ready(rig.profile().sync_snapshot(index, changed, &stamp));
    written(result, objects, objects_took)
}

/// Import `count` files into `parent` as one operation: every file object first, the
/// snapshot last.
fn import(rig: &DiskRig, index: &mut LibraryIndex, count: u32, parent: &str) -> Written {
    let started = Instant::now();
    let mut changed = BTreeSet::new();
    for n in 0..count {
        let name = format!("file-{n}.jpg");
        let (_, ids) = commit_upload(rig, index, (n, &name), parent, "op-import");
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
        let file = FileId::new(uuid(4, n)).expect("file id");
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

/// Run `operation` and print how long it took and what it wrote.
fn measured(what: &str, operation: impl FnOnce() -> Written) {
    let started = Instant::now();
    let written = operation();
    let took = started.elapsed();
    println!(
        "MEASURED {what}: {:.3} s ({:.3} s object versions, {:.3} s snapshot); {} object version(s); {} snapshot version(s) writing {} entity file(s)",
        took.as_secs_f64(),
        written.objects_took.as_secs_f64(),
        took.saturating_sub(written.objects_took).as_secs_f64(),
        written.objects,
        written.snapshot,
        written.entities,
    );
    if let Some(code) = written.refused {
        println!("MEASURED {what}: the snapshot version was REFUSED ({code})");
    }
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
    let file = FileId::new(uuid(4, n)).expect("file id");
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
    let last = uuid(4, FILES - 1);
    assert_eq!(index.effective_deleted(&last), Some(deleted()));
    assert_eq!(index.home_collection(&last), Some(other.as_str()));
    assert_eq!(rig.versions(&format!("aggregates/{folder}")), 2);
    assert_eq!(rig.versions(&format!("files/{last}")), 2);
    let pending = ready(rig.profile().pending()).expect("pending");
    println!(
        "operations left pending by a refused snapshot version: {}",
        pending.len()
    );
}

/// Commit `count` file objects into `parent` and leave the snapshot as it is.
fn import_objects(rig: &DiskRig, index: &mut LibraryIndex, count: u32, parent: &str) {
    for n in 0..count {
        let name = format!("file-{n}.jpg");
        commit_upload(rig, index, (n, &name), parent, "op-import");
    }
}

/// Rebuild the snapshot of `rig` after its snapshot object was deleted, and print the cost.
fn measure_rebuild(rig: &DiskRig, scratch: &Scratch, what: &str) {
    let snapshot = scratch.0.join("root").join("snapshot");
    std::fs::remove_dir_all(snapshot).expect("delete the snapshot");
    measured(what, || {
        let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild")));
        written(rebuilt.map(|rebuilt| rebuilt.receipt), 0, Duration::ZERO)
    });
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_a_snapshot_rebuild_of_a_library_of_10_000_files() {
    let scratch = Scratch::new("rebuild-10k");
    let rig = Rig::on_disk(&scratch.0);
    let (mut index, _, folder, _) = organised(&rig);
    import_objects(&rig, &mut index, FILES, &folder);
    measure_rebuild(
        &rig,
        &scratch,
        "snapshot rebuild of a library of 10,000 files",
    );
    assert_eq!(
        rig.snapshot_files(),
        index.snapshot_files().expect("entities")
    );
}

/// The rebuild of 100,000 files up to the snapshot commit: reading every object at its head
/// and deriving every entity file, or the refusal of that read. The commit of 100,000 entity
/// files in one version is refused by the engine's inventory bound and is not run here
/// (`resources/tasks/Task-API-F2.36-Conflict.md`).
#[test]
#[ignore = "a measurement, run on request"]
fn measure_reading_a_library_of_100_000_files_from_its_objects() {
    let scratch = Scratch::new("read-100k");
    let rig = Rig::on_disk(&scratch.0);
    let (mut index, _, folder, _) = organised(&rig);
    let started = Instant::now();
    import_objects(&rig, &mut index, REBUILD_FILES, &folder);
    let setup = started.elapsed().as_secs_f64();
    println!("setup: 100,000 file object versions in {setup:.3} s");
    let started = Instant::now();
    let read = match ready(rig.profile().read_objects()) {
        Ok(read) => read,
        Err(error) => {
            let took = started.elapsed().as_secs_f64();
            let code = error.code();
            println!("MEASURED snapshot rebuild of a library of 100,000 files: reading the objects was REFUSED ({code}) after {took:.3} s");
            return;
        }
    };
    let read_took = started.elapsed().as_secs_f64();
    let started = Instant::now();
    let files = read.index.snapshot_files().expect("entities");
    let derive_took = started.elapsed().as_secs_f64();
    println!(
        "MEASURED snapshot rebuild of a library of 100,000 files, up to the commit: {read_took:.3} s reading {} objects, {derive_took:.3} s deriving {} entity file(s)",
        read.index.len(),
        files.len(),
    );
    assert_eq!(read.index, index);
}
