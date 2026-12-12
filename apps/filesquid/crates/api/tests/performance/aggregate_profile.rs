//! Task API-F2.36 (API-S-039, ADR 042 Assumptions): what the aggregate layout costs, in time
//! and in versions written, on the in-memory storage backend. Each test is ignored by
//! default and prints one line per measurement; the walkthrough records the lines.
//!
//! ```text
//! cargo test -p filesquid-api --release --test performance_aggregate_profile --locked \
//!     -- --ignored --nocapture --test-threads 1
//! ```

#[path = "../support/aggregate_fixture.rs"]
mod fixture;

use filesquid_metadata::item::order_key_between;
use fixture::*;
use std::time::{Duration, Instant};

/// The files of the five measurements that share one library.
const FILES: u32 = 10_000;

/// The files of the rebuild measurement.
const REBUILD_FILES: u32 = 100_000;

/// What one measured operation wrote.
struct Written {
    /// Versions of file objects and aggregate objects.
    objects: usize,
    /// Versions of the derived snapshot.
    snapshot: usize,
    /// Entity files the snapshot version wrote.
    entities: usize,
}

/// Print one measurement line.
fn report(what: &str, took: Duration, written: &Written) {
    println!(
        "MEASURED {what}: {:.3} s, {} object version(s), {} snapshot version(s) writing {} entity file(s)",
        took.as_secs_f64(),
        written.objects,
        written.snapshot,
        written.entities,
    );
}

/// Bring the snapshot up to date with `changed` under `operation_id` and count what it wrote.
fn sync(
    rig: &Rig,
    index: &LibraryIndex,
    changed: &BTreeSet<String>,
    operation_id: &str,
) -> (usize, usize) {
    let stamp = rig.guard(operation_id).stamp(None);
    let receipt = ready(rig.profile().sync_snapshot(index, changed, &stamp)).expect("snapshot");
    match receipt {
        Some(receipt) => (1, receipt.written.len()),
        None => (0, 0),
    }
}

/// Import `count` files into `parent` as one operation: every file object first, the
/// snapshot last.
fn import(rig: &Rig, index: &mut LibraryIndex, count: u32, parent: &str) -> Written {
    let mut changed = BTreeSet::new();
    for n in 0..count {
        let name = format!("file-{n}.jpg");
        let (_, ids) = commit_upload(rig, index, (n, &name), parent, "op-import");
        changed.extend(ids);
    }
    let (snapshot, entities) = sync(rig, index, &changed, "op-import");
    Written {
        objects: count as usize,
        snapshot,
        entities,
    }
}

/// Write `item` under `operation_id` without the snapshot; answer the changed identifiers.
fn commit(
    rig: &Rig,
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

/// Write one aggregate record and the snapshot, as one operation.
fn write_one(
    rig: &Rig,
    index: &mut LibraryIndex,
    record: AggregateRecord,
    operation_id: &str,
) -> Written {
    let changed = commit(rig, index, &ItemRecord::Aggregate(record), operation_id);
    let (snapshot, entities) = sync(rig, index, &changed, operation_id);
    Written {
        objects: 1,
        snapshot,
        entities,
    }
}

/// Hide every imported file, one version each, then the snapshot once.
fn hide_all(rig: &Rig, index: &mut LibraryIndex) -> Written {
    let mut changed = BTreeSet::new();
    for n in 0..FILES {
        let file = FileId::new(uuid(4, n)).expect("file id");
        let mut record = file_record(rig, &file);
        record.item_mut().set_hidden(true);
        changed.extend(commit(rig, index, &file_item(&file, record), "op-hide"));
    }
    let (snapshot, entities) = sync(rig, index, &changed, "op-hide");
    Written {
        objects: FILES as usize,
        snapshot,
        entities,
    }
}

/// Run `operation` and report how long it took and what it wrote.
fn measured(what: &str, operation: impl FnOnce() -> Written) {
    let started = Instant::now();
    let written = operation();
    report(what, started.elapsed(), &written);
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_ten_thousand_files_in_one_folder() {
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    let other = uuid(1, 2);
    let record = aggregate(&other, TYPE_COLLECTION, "Winter", None);
    write_one(&rig, &mut index, record, "op-setup");
    measured("import of 10,000 files into one folder", || {
        import(&rig, &mut index, FILES, &folder)
    });
    measured("moving a folder of 10,000 files", || {
        let mut record = aggregate_record(&rig, &folder);
        record
            .item_mut()
            .set_parent_id(Some(&other))
            .expect("parent");
        write_one(&rig, &mut index, record, "op-move")
    });
    measured(
        "moving one item to a new position in a folder of 10,000",
        || {
            let file = FileId::new(uuid(4, 5_000)).expect("file id");
            let mut record = file_record(&rig, &file);
            let key = order_key_between(None, None).expect("key");
            record.item_mut().set_order_key(Some(&key)).expect("order");
            let changed = commit(&rig, &mut index, &file_item(&file, record), "op-reorder");
            let (snapshot, entities) = sync(&rig, &index, &changed, "op-reorder");
            Written {
                objects: 1,
                snapshot,
                entities,
            }
        },
    );
    measured("hiding 10,000 selected files", || {
        hide_all(&rig, &mut index)
    });
    measured("deleting a collection of 10,000 files", || {
        let mut record = aggregate_record(&rig, &other);
        record
            .item_mut()
            .set_deleted(DELETED_AT, PURGE_AFTER)
            .expect("deleted");
        write_one(&rig, &mut index, record, "op-delete")
    });
    let last = FileId::new(uuid(4, FILES - 1)).expect("file id");
    assert_eq!(index.effective_deleted(last.as_str()), Some(deleted()));
    assert_eq!(index.home_collection(last.as_str()), Some(other.as_str()));
    assert_eq!(collection, uuid(1, 1));
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_a_snapshot_rebuild_of_a_library_of_100_000_files() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let started = Instant::now();
    import(&rig, &mut index, REBUILD_FILES, &folder);
    println!(
        "SETUP import of 100,000 files: {:.3} s",
        started.elapsed().as_secs_f64()
    );
    let before = rig.snapshot_files();
    rig.delete_prefix("snapshot/");
    measured("snapshot rebuild of a library of 100,000 files", || {
        let rebuilt =
            ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild"))).expect("rebuild");
        let receipt = rebuilt.receipt.expect("a snapshot version");
        Written {
            objects: 0,
            snapshot: 1,
            entities: receipt.written.len(),
        }
    });
    assert_eq!(rig.snapshot_files().len(), before.len());
    assert_eq!(before.len(), REBUILD_FILES as usize + 4);
}
