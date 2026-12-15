//! TDD tests for Task DE-1.10: catalog schema v6, aggregate-object rebuild & reconcile,
//! per-object intent, crash recovery between object versions and derived snapshot shards,
//! snapshot-only layout refusal, missing-parent handling, and aggregate-safe expiry.

#[path = "../support/catalog_fixture.rs"]
mod fixture;

use filesquid_api::canonical::derived::{SNAPSHOT_EXTENSION_DIR, SNAPSHOT_MANIFEST_KEY};
use filesquid_api::canonical::layout::SNAPSHOT_ROOT;
use filesquid_api::canonical::{new_upload_record, UploadInput};
use filesquid_api::journal::{JournalEntry, MemoryJournal, Outcome};
use filesquid_api::library::{
    CatalogError, FileListing, FileScope, LibraryCatalog, LibraryCommand, LibraryService,
    VisibilityFilter,
};
use filesquid_api::operation::OperationId;
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::import::NameForm;
use filesquid_metadata::store::ocfl::OcflStore;
use filesquid_native::catalog::{RegisterFile, Registration};
use filesquid_native::{CommitProbe, CATALOG_SCHEMA_VERSION, RECONCILE_OPERATION};
use filesquid_ocfl::storage::{complete_immediately, FsBackend};
use filesquid_ocfl::validate::validate_storage_root;
use filesquid_ocfl::write::{Clock, LeaseConfig, LeaseStore};
use fixture::{all_entries, folders_dir, temp_root, Fixture};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct TestClock(i64);

impl Clock for TestClock {
    fn now_millis(&self) -> Option<u64> {
        u64::try_from(self.0).ok()
    }
}

/// Snapshot every file relative path -> bytes in `dir` for byte-for-byte invariance checks.
fn tree_bytes(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, cur: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(cur) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.is_file() {
                let rel = path.strip_prefix(root).expect("rel").to_path_buf();
                let bytes = std::fs::read(&path).expect("read");
                out.insert(rel, bytes);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// Recursively copy `src` into `dst`.
fn copy_tree(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("mkdir");
    for entry in std::fs::read_dir(src).expect("read_dir").flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_tree(&from, &to);
        } else {
            std::fs::copy(&from, &to).expect("copy");
        }
    }
}

/// Validate `dir` as an OCFL 1.1 storage root with zero error findings.
fn assert_valid_ocfl_1_1(dir: &Path) {
    let scratch = dir.with_extension("val-scratch");
    let backend = FsBackend::new(dir, &scratch).expect("backend");
    let report = complete_immediately(validate_storage_root(&backend))
        .expect("immediate")
        .expect("validate");
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(
        report.is_valid(),
        "OCFL 1.1 validation failed for {dir:?}: {report:?}"
    );
}

#[test]
fn schema_steps_from_v5_to_v6_keeping_receipts_and_intents_and_refuses_v7() {
    assert_eq!(CATALOG_SCHEMA_VERSION, 6);
    let fx = Fixture::new("de110-schema");
    let lib = fx.create_library("Schema Test");
    let db_path = fx.file_of(&lib);

    // Verify v6 and no snapshot_version column on library table.
    {
        let conn = Connection::open(&db_path).expect("open");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("user_version");
        assert_eq!(version, 6);
        let has_snapshot_version: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('library') WHERE name = 'snapshot_version')",
                [],
                |r| r.get(0),
            )
            .expect("pragma");
        assert!(
            !has_snapshot_version,
            "v6 catalog must not store snapshot_version"
        );
    }

    // Test v5 -> v6 migration preserving receipts & pending_intents while replacing index tables.
    {
        let root_mig = fx.release();
        let conn = Connection::open(&db_path).expect("open");
        conn.execute_batch(&format!(
            "PRAGMA foreign_keys = OFF;
             DROP TABLE IF EXISTS virtual_members;
             DROP TABLE IF EXISTS files;
             DROP TABLE IF EXISTS aggregates;
             DROP TABLE IF EXISTS library;
             DROP TABLE IF EXISTS pending_intents;
             CREATE TABLE library (singleton INTEGER PRIMARY KEY CHECK (singleton = 1), id TEXT NOT NULL, repository_id TEXT NOT NULL, name TEXT NOT NULL, revision INTEGER NOT NULL DEFAULT 1, snapshot_version TEXT NOT NULL DEFAULT 'v1', created_order INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE pending_intents (operation_id TEXT PRIMARY KEY, operation TEXT NOT NULL, expected_revision TEXT NOT NULL, recorded_at_ms INTEGER NOT NULL);
             INSERT INTO library (singleton, id, repository_id, name, revision, snapshot_version, created_order) VALUES (1, '{}', 'repo', 'Old', 1, 'v1', 0);
             INSERT INTO receipts (operation_id, revision, created_id) VALUES ('op-v5-kept', 'v1', 'c-v5');
             INSERT INTO pending_intents (operation_id, operation, expected_revision, recorded_at_ms) VALUES ('op-v5-intent', 'library.collection.create', '0', 100);
             PRAGMA user_version = 5;",
            lib.as_str()
        ))
        .expect("seed v5");
        drop(conn);
        let reopened = Fixture::over(root_mig, Arc::new(MemoryJournal::new("desktop")));
        let kept_receipt = reopened
            .catalog
            .receipt(&OperationId::new("op-v5-kept").expect("op"))
            .expect("read receipt");
        assert!(kept_receipt.is_some(), "v5->v6 must preserve receipts");
        let kept_intents = reopened.catalog.pending_intents(&lib, 10).expect("intents");
        assert!(
            kept_intents
                .iter()
                .any(|i| i.operation_id.as_str() == "op-v5-intent"),
            "v5->v6 must preserve pending_intents: {kept_intents:?}"
        );
        // Inject corrupted JSON & missing fields into pending_intents.objects and assert error.
        let conn = Connection::open(&db_path).expect("open");
        conn.execute(
            "UPDATE pending_intents SET objects = 'not-json' WHERE operation_id = 'op-v5-intent'",
            [],
        )
        .expect("corrupt json");
        drop(conn);
        assert!(
            reopened.catalog.pending_intents(&lib, 10).is_err(),
            "malformed JSON in pending_intents.objects must fail"
        );
        let conn = Connection::open(&db_path).expect("open");
        conn.execute(
            "UPDATE pending_intents SET objects = '[{\"object_id\":\"x\"}]' WHERE operation_id = 'op-v5-intent'",
            [],
        )
        .expect("missing field");
        drop(conn);
        assert!(
            reopened.catalog.pending_intents(&lib, 10).is_err(),
            "missing expected_version in pending_intents.objects must fail"
        );
        let root_v7 = reopened.release();
        {
            let conn = Connection::open(&db_path).expect("open");
            conn.pragma_update(None, "user_version", 7).expect("v7");
        }
        let journal = Arc::new(MemoryJournal::new("desktop"));
        let reopened_v7 = Fixture::over(root_v7, journal);
        let err = reopened_v7
            .attach(&lib, &reopened_v7.folder_of(&lib))
            .expect_err("v7 must be refused");
        assert!(matches!(err, CatalogError::Failed(_)), "{err:?}");
    }
}

#[test]
fn snapshot_only_folder_is_refused_before_migration_and_byte_for_byte_unchanged() {
    let root = temp_root("de110-legacy");
    let lib = LibraryId::new("3f0d4b7c-3a1e-4b9a-8c2d-5e6f7a8b9c0d").expect("lib");
    let folder = folders_dir(&root).join(lib.as_str());
    std::fs::create_dir_all(folder.join(SNAPSHOT_ROOT)).expect("mkdir");
    std::fs::write(folder.join("0=ocfl_1.1"), b"ocfl_1.1\n").expect("decl");
    std::fs::write(
        folder.join(SNAPSHOT_ROOT).join("0=ocfl_object_1.1"),
        b"ocfl_object_1.1\n",
    )
    .expect("obj decl");
    let before = tree_bytes(&folder);

    // Put a v5 SQLite file in place; attach must refuse before migrating it.
    let db_path = root.join(format!("{}.sqlite", lib.as_str()));
    {
        let conn = Connection::open(&db_path).expect("open");
        conn.pragma_update(None, "user_version", 5).expect("v5");
    }

    let journal = Arc::new(MemoryJournal::new("desktop"));
    let fx = Fixture::over(root, journal);
    let err = fx
        .attach(&lib, &folder)
        .expect_err("snapshot-only folder must be refused");
    assert!(
        matches!(&err, CatalogError::Failed(m) if m.contains("library_layout_unsupported")),
        "{err:?}"
    );
    assert_eq!(
        tree_bytes(&folder),
        before,
        "folder must be byte-for-byte unchanged"
    );
    let conn = Connection::open(&db_path).expect("open");
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("version");
    assert_eq!(
        version, 5,
        "v5 catalog must not be migrated for a snapshot-only library"
    );
}

#[test]
fn copied_library_rebuilds_from_objects_with_and_without_derived_snapshot_and_validates_ocfl() {
    let fx = Fixture::new("de110-copy");
    let lib = fx.create_library("Portable");
    assert!(fx.catalog.aggregate_mode());

    let col = fx.create_collection(&lib, "Photos");
    let f1 = FileId::new("11111111-1111-4111-8111-111111111111").expect("f1");
    let f2 = FileId::new("22222222-2222-4222-8222-222222222222").expect("f2");
    let f3 = FileId::new("33333333-3333-4333-8333-333333333333").expect("f3");
    for (fid, path) in [(&f1, "Trips/a.jpg"), (&f2, "Trips/b.jpg"), (&f3, "c.jpg")] {
        let reg = fx
            .catalog
            .register_file(
                &lib,
                &RegisterFile {
                    file_id: fid.clone(),
                    collection_id: col.clone(),
                    path: path.to_string(),
                },
                JournalEntry::new("import.register", Outcome::Succeeded),
            )
            .expect("register");
        assert!(matches!(reg, Registration::Registered { .. }), "{reg:?}");
    }
    let f2_rev = fx
        .catalog
        .object_revision(&lib, f2.as_str())
        .expect("rev")
        .expect("some");
    fx.run(
        &f2_rev,
        LibraryCommand::HideFiles {
            library_id: lib.clone(),
            file_ids: vec![f2.clone()],
        },
    );
    let f3_rev = fx
        .catalog
        .object_revision(&lib, f3.as_str())
        .expect("rev")
        .expect("some");
    fx.run(
        &f3_rev,
        LibraryCommand::DeleteFiles {
            library_id: lib.clone(),
            file_ids: vec![f3.clone()],
        },
    );

    let orig_folder = fx.folder_of(&lib);
    assert!(orig_folder.join(SNAPSHOT_MANIFEST_KEY).exists());
    assert!(!orig_folder.join(SNAPSHOT_ROOT).exists());
    assert_valid_ocfl_1_1(&orig_folder);

    // Copy WITHOUT extensions/filesquid-snapshot/ into a fresh catalog directory and reopen.
    let copy_fx = Fixture::new("de110-copy-nosnap");
    let copy_folder = copy_fx.folder_of(&lib);
    copy_tree(&orig_folder, &copy_folder);
    std::fs::remove_dir_all(copy_folder.join(SNAPSHOT_EXTENSION_DIR)).expect("rm snap");
    let _ = std::fs::remove_dir(copy_folder.join("extensions"));
    assert_valid_ocfl_1_1(&copy_folder);

    let report = copy_fx.attach(&lib, &copy_folder).expect("attach copy");
    assert!(report.rebuilt);
    assert_eq!(report.unregistered, 0);
    assert!(
        copy_folder.join(SNAPSHOT_MANIFEST_KEY).exists(),
        "derived snapshot rebuilt"
    );
    assert_valid_ocfl_1_1(&copy_folder);

    let ordinary = copy_fx
        .catalog
        .files(
            &FileListing {
                library_id: lib.clone(),
                scope: FileScope::Collection {
                    collection_id: col.clone(),
                },
                visibility: VisibilityFilter::Ordinary,
            },
            None,
            10,
        )
        .expect("ordinary");
    let hidden = copy_fx
        .catalog
        .files(
            &FileListing {
                library_id: lib.clone(),
                scope: FileScope::Collection {
                    collection_id: col.clone(),
                },
                visibility: VisibilityFilter::Hidden,
            },
            None,
            10,
        )
        .expect("hidden");
    let deleted = copy_fx
        .catalog
        .files(
            &FileListing {
                library_id: lib.clone(),
                scope: FileScope::Collection {
                    collection_id: col.clone(),
                },
                visibility: VisibilityFilter::Deleted,
            },
            None,
            10,
        )
        .expect("deleted");
    assert_eq!(ordinary.len(), 1);
    assert_eq!(ordinary[0].item.file.id(), &f1);
    assert_eq!(hidden.len(), 1);
    assert_eq!(hidden[0].item.file.id(), &f2);
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0].item.file.id(), &f3);

    // Also verify rebuild when derived snapshot is incomplete (`state: "building"`) or disagrees.
    let manifest_path = copy_folder.join(SNAPSHOT_MANIFEST_KEY);
    let raw = std::fs::read_to_string(&manifest_path).expect("read manifest");
    let incomplete = raw.replace("\"complete\"", "\"building\"");
    std::fs::write(&manifest_path, incomplete).expect("write incomplete");
    let copy_root = copy_fx.release();
    let reopened_inc = Fixture::over(copy_root, Arc::new(MemoryJournal::new("desktop")));
    let repaired: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).expect("repaired")).expect("json");
    assert_eq!(repaired["state"], "complete", "incomplete snapshot rebuilt");
    // Corrupt shard to force disagreeing snapshot rebuild.
    let shards_dir = copy_folder.join(SNAPSHOT_EXTENSION_DIR).join("shards");
    if let Ok(entries) = std::fs::read_dir(&shards_dir) {
        if let Some(Ok(first)) = entries.into_iter().next() {
            std::fs::write(first.path(), b"{\"entries\":{}}").expect("corrupt shard");
        }
    }
    let copy_root2 = reopened_inc.release();
    let reopened_dis = Fixture::over(copy_root2, Arc::new(MemoryJournal::new("desktop")));
    assert_eq!(
        reopened_dis
            .catalog
            .collections(&lib, None, 10)
            .expect("cols")
            .len(),
        1,
        "disagreeing snapshot rebuilt from objects"
    );
}

#[test]
fn file_object_with_missing_parent_is_reported_and_never_placed() {
    let fx = Fixture::new("de110-orphan");
    let lib = fx.create_library("Orphan Test");
    let folder = fx.folder_of(&lib);

    // Write a file object whose parent_id points to a missing aggregate.
    let orphan_id = "66666666-6666-4666-8666-666666666666";
    let fid = FileId::new(orphan_id).expect("fid");
    let input = UploadInput {
        name: "orphan.jpg",
        name_normalization: NameForm::Nfc,
        declared_size: 0,
        media_type: "image/jpeg",
        last_modified: None,
        operation_id: None,
        started: "2026-01-01T00:00:00Z",
        finished: "2026-01-01T00:00:00Z",
        object_version: "v1",
    };
    let mut rec = new_upload_record(&fid, &input, b"").expect("rec");
    rec.item_mut()
        .set_parent_id(Some("99999999-9999-4999-8999-999999999999"))
        .expect("parent");
    let backend = FsBackend::new(&folder, folder.with_extension("oscratch")).expect("be");
    let staging = FsBackend::new(
        fx.root.join("orphan-stage"),
        fx.root.join("orphan-stage-scratch"),
    )
    .expect("st");
    let lease_backend = FsBackend::new(
        fx.root.join("orphan-leases"),
        fx.root.join("orphan-leases-scratch"),
    )
    .expect("lb");
    let leases = LeaseStore::new(
        lease_backend,
        "leases",
        TestClock(1_700_000_000_000),
        LeaseConfig::default(),
    )
    .expect("leases");
    let store = OcflStore {
        storage: &backend,
        reservations: &leases,
        staging: &staging,
        staging_prefix: "orphan".to_string(),
        holder: "test".to_string(),
        clock: TestClock(1_700_000_000_000),
        object_root: |oid: &str| {
            let uuid = oid.strip_prefix("urn:uuid:").unwrap_or(oid);
            format!("files/{uuid}")
        },
    };
    let orig = filesquid_api::canonical::original::original_path_of(&fid, &rec).expect("orig");
    let comp = filesquid_api::canonical::original::companion_path(&fid).expect("comp");
    let fref = FileRef::new(&format!("urn:uuid:{orphan_id}"), &orig)
        .and_then(|r| r.with_record_path(&comp))
        .expect("fref");
    complete_immediately(store.commit_file_record(&fref, &rec))
        .expect("imm")
        .expect("commit orphan");

    // Delete SQLite index and reopen to force reconcile.
    let db_path = fx.file_of(&lib);
    let root = fx.release();
    let _ = std::fs::remove_file(&db_path);
    let journal = Arc::new(MemoryJournal::new("desktop"));
    let catalog = filesquid_native::SqliteCatalog::open(&root, journal.clone()).expect("open");
    let locations = filesquid_native::HostLocations::new(&fixture::data_dir(&root));
    let loc = locations.register(&folder).expect("reg");
    let report = catalog
        .attach(&filesquid_native::LibraryFolder {
            library_id: lib.clone(),
            repository_id: filesquid_core::RepositoryId::new(fixture::REPOSITORY).expect("repo"),
            name: "Orphan Test".into(),
            root: locations.root_of(&loc).expect("root"),
            identity: locations.identity_of(&loc).expect("id"),
        })
        .expect("reconcile");
    assert!(report.rebuilt);
    assert_eq!(report.unregistered, 1);
    assert!(catalog.file(&fid).expect("read").is_none());
    let entries = all_entries(journal.as_ref());
    assert!(
        entries.iter().any(|e| e.operation == RECONCILE_OPERATION
            && e.target_ids.iter().any(|t| t == "unregistered:1")),
        "{entries:?}"
    );
}

struct CrashBetweenObjectsAndSnapshot {
    fired: AtomicBool,
}

impl CommitProbe for CrashBetweenObjectsAndSnapshot {
    fn between_objects_and_snapshot(&self, _operation_id: &str) -> Result<(), CatalogError> {
        if !self.fired.swap(true, Ordering::SeqCst) {
            return Err(CatalogError::Unavailable(
                "simulated crash before snapshot".into(),
            ));
        }
        Ok(())
    }
}

#[test]
fn crash_between_object_versions_and_snapshot_rewrite_resumes_once_under_same_op_id() {
    let root = temp_root("de110-crash-resume");
    let journal = Arc::new(MemoryJournal::new("desktop"));
    let probe = Arc::new(CrashBetweenObjectsAndSnapshot {
        fired: AtomicBool::new(false),
    });
    let fx = Fixture::crashing(root, journal.clone(), probe.clone());
    let lib = fx.create_library("Crash Test");
    let op = OperationId::new("op-crash-col").expect("op");
    let col_res = fx.run_as(
        op.clone(),
        "0",
        LibraryCommand::CreateCollection {
            library_id: lib.clone(),
            title: "Trips".into(),
            folder_id: None,
            sort: Default::default(),
        },
    );
    assert!(
        col_res.is_err(),
        "probe must simulate crash between object and snapshot"
    );
    assert!(probe.fired.load(Ordering::SeqCst));

    // Pending intent must be recorded with the operation's objects & expected versions.
    let intents = fx.catalog.pending_intents(&lib, 10).expect("intents");
    assert_eq!(intents.len(), 1);
    assert_eq!(intents[0].operation_id.as_str(), "op-crash-col");
    assert!(
        !intents[0].objects.is_empty(),
        "intent must name changed objects and expected versions"
    );

    // Reopen without crash probe: reconcile resumes snapshot once and clears intent.
    let root = fx.release();
    let fx2 = Fixture::over(root, journal);
    assert!(fx2
        .catalog
        .pending_intents(&lib, 10)
        .expect("intents")
        .is_empty());
    let cols = fx2.catalog.collections(&lib, None, 10).expect("cols");
    assert_eq!(cols.len(), 1);
    assert_eq!(cols[0].item.title(), "Trips");

    // Replaying the same op ID returns its restored receipt without writing a second version.
    let replay = fx2
        .run_as(
            op,
            "0",
            LibraryCommand::CreateCollection {
                library_id: lib.clone(),
                title: "Trips".into(),
                folder_id: None,
                sort: Default::default(),
            },
        )
        .expect("replay");
    assert_eq!(
        replay.created_id.as_deref(),
        Some(cols[0].item.id().as_str())
    );
}

#[test]
fn expiry_purges_files_by_record_dates_and_never_expires_aggregates() {
    let fx = Fixture::new("de110-expiry");
    let clock_ms = Arc::new(AtomicI64::new(1_700_000_000_000));
    let clock_ref = clock_ms.clone();
    let service = LibraryService::new(fx.catalog.clone(), fx.writer.sender())
        .with_clock(Arc::new(move || clock_ref.load(Ordering::SeqCst)));

    let lib = fx.create_library("Expiry Test");
    let lib_rev = fx
        .catalog
        .object_revision(&lib, lib.as_str())
        .expect("rev")
        .expect("some");
    fx.run(
        &lib_rev,
        LibraryCommand::SetLibraryRetention {
            library_id: lib.clone(),
            retention_days: Some(7),
        },
    );
    assert_eq!(
        fx.catalog
            .library(&lib)
            .expect("lib")
            .expect("some")
            .retention_days,
        Some(7)
    );

    let col = fx.create_collection(&lib, "Temp");
    let fid = FileId::new("77777777-7777-4777-8777-777777777777").expect("fid");
    fx.catalog
        .register_file(
            &lib,
            &RegisterFile {
                file_id: fid.clone(),
                collection_id: col.clone(),
                path: "soon.jpg".to_string(),
            },
            JournalEntry::new("import.register", Outcome::Succeeded),
        )
        .expect("reg");

    // Delete the collection (with confirmation) -> file inherits effective deleted state.
    let col_rev = fx
        .catalog
        .object_revision(&lib, col.as_str())
        .expect("rev")
        .expect("some");
    let envelope = filesquid_api::operation::CommandEnvelope::new(
        fx.op(),
        filesquid_api::operation::ExpectedRevision::new(&col_rev).expect("rev"),
        filesquid_api::operation::OperationScope::new("library").expect("scope"),
    );
    service
        .execute(
            "user:ana",
            filesquid_api::library::CommandRequest {
                envelope,
                command: LibraryCommand::DeleteCollection {
                    library_id: lib.clone(),
                    collection_id: col.clone(),
                    confirmed: true,
                },
            },
        )
        .expect("delete col");

    // Advance clock past 7 days and run expiry: file is purged, empty deleted aggregate stays!
    clock_ms.fetch_add(8 * 24 * 60 * 60 * 1_000, Ordering::SeqCst);
    let done = service
        .expire_library("system", &lib, fx.catalog.as_ref())
        .expect("expire");
    assert_eq!(done.expired, 1);
    assert!(
        fx.catalog.file(&fid).expect("file").is_none(),
        "expired file must be purged"
    );
    assert_eq!(
        fx.catalog
            .is_aggregate_deleted(&lib, col.as_str())
            .expect("del"),
        Some(true),
        "empty deleted aggregate must NEVER expire"
    );
}
