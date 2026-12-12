//! Task API-F2.36 (API-S-039, ADR 042): aggregate objects, parent links and the derived
//! snapshot in the `canonical` profile, against the in-memory storage backend.
//!
//! The layout: one aggregate object for the library and for each collection, folder and
//! virtual collection, `parent_id` on every file and aggregate, one version per changed
//! object, and a snapshot that is derived from those objects and can be rebuilt from them.

#[path = "../support/aggregate_fixture.rs"]
mod fixture;

use fixture::*;

#[test]
fn the_layout_names_aggregates_and_the_snapshot_apart() {
    let library = LibraryId::new(LIB).unwrap();
    assert_eq!(
        aggregate_object_root(LIB).unwrap(),
        format!("aggregates/{LIB}")
    );
    assert_eq!(aggregate_object_id(LIB), format!("urn:uuid:{LIB}"));
    assert_eq!(
        aggregate_record_path(LIB).unwrap(),
        format!("metadata/{LIB}.metadata.md")
    );
    assert_eq!(
        derived_snapshot_id(&library),
        format!("urn:filesquid:snapshot:{LIB}")
    );
    assert_ne!(derived_snapshot_id(&library), aggregate_object_id(LIB));
    assert_eq!(
        snapshot_library_of(&derived_snapshot_id(&library)).as_deref(),
        Some(LIB)
    );
    assert_eq!(snapshot_library_of(&format!("urn:uuid:{LIB}")), None);
    assert!(aggregate_object_root("../x").is_err());
    assert_eq!(MAX_PARENT_DEPTH, 16);
}

#[test]
fn a_new_library_has_exactly_one_library_aggregate_and_a_snapshot_derived_from_it() {
    let rig = Rig::new();
    let index = rig.library();
    assert_eq!(index.len(), 1);
    let record = aggregate_record(&rig, LIB);
    assert_eq!(record.kind(), TYPE_LIBRARY);
    assert_eq!(record.title(), "Family archive");
    assert_eq!(record.creation(), Some(&creation()));
    assert_eq!(record.retention_days(), None);
    assert_eq!(record.item().parent_id(), None);
    let stored = RigKeys::object_roots(&rig);
    assert_eq!(
        stored,
        [format!("aggregates/{LIB}"), "snapshot".to_string()]
    );
    let snapshot = ready(Object::open(&rig.root, SNAPSHOT_ROOT)).unwrap();
    assert_eq!(snapshot.id(), format!("urn:filesquid:snapshot:{LIB}"));
    assert_eq!(
        rig.snapshot_files().keys().collect::<Vec<_>>(),
        ["library.json"]
    );
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
    assert!(rig.journal.take().is_empty());
}

#[test]
fn the_library_type_is_reserved_and_a_library_is_created_once() {
    let rig = Rig::new();
    let mut index = rig.library();
    let second = AggregateRecord::library(&uuid(9, 1), "Another", creation()).unwrap();
    let refused = write(&rig, &mut index, &ItemRecord::Aggregate(second), "op-2");
    assert!(
        matches!(refused, Err(ProfileError::TypeReserved)),
        "{refused:?}"
    );
    assert_eq!(rig.versions(&format!("aggregates/{}", uuid(9, 1))), 0);
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1);
    assert_eq!(
        journaled[0].error_code.as_deref(),
        Some("aggregate_type_reserved")
    );
    let again = ready(rig.profile().create_library(
        "Again",
        creation(),
        &CommitOptions::default(),
        &rig.guard("op-3"),
    ));
    assert!(
        matches!(again, Err(ProfileError::LibraryExists)),
        "{again:?}"
    );
    assert_eq!(rig.versions(&format!("aggregates/{LIB}")), 1);
}

#[test]
fn the_library_aggregate_keeps_the_name_and_the_retention_period() {
    let rig = Rig::new();
    let mut index = rig.library();
    let mut record = aggregate_record(&rig, LIB);
    record.set_retention_days(Some(45)).unwrap();
    record.set_title("Family").unwrap();
    write(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(record),
        "op-retain",
    )
    .unwrap()
    .unwrap();
    assert_eq!(rig.versions(&format!("aggregates/{LIB}")), 2);
    rig.delete_prefix("snapshot/");
    let read = ready(rig.profile().read_objects()).unwrap();
    let library = read.index.get(LIB).unwrap();
    assert_eq!(library.retention_days, Some(45));
    assert_eq!(library.name, "Family");
    assert_eq!(library.creation.as_ref(), Some(&creation()));
}

#[test]
fn a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object() {
    let rig = Rig::new();
    let mut index = rig.library();
    let (collection, folder, list) = (uuid(1, 1), uuid(2, 1), uuid(3, 1));
    let records = [
        aggregate(&collection, TYPE_COLLECTION, "Summer", None),
        aggregate(&folder, TYPE_FOLDER, "Letters", Some(&collection)),
        aggregate(&list, TYPE_VIRTUAL_COLLECTION, "Best", None),
    ];
    for (n, record) in records.iter().enumerate() {
        let operation = CommitOperation::new(
            OperationId::new(format!("op-{n}")).unwrap(),
            OperationKind::CatalogOrganisation,
            "2026-12-12T00:00:00Z",
        );
        let recorder = CommitRecorder::new(provenance(), operation.clone(), n as i64 + 1);
        let meta = commit_meta(&provenance(), &operation, "2026-12-12T00:00:00Z");
        let options = CommitOptions {
            user: meta.user.clone(),
            message: meta.message.clone(),
            bound: Some(&recorder),
        };
        let item = ItemRecord::Aggregate(record.clone());
        let guard = rig.guard("op");
        let receipt = ready(
            rig.profile()
                .write_item(&mut index, &item, &options, &guard),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            receipt.object_id,
            format!("urn:uuid:{}", record.identifier())
        );
    }
    for record in &records {
        let id = record.identifier();
        let root = format!("aggregates/{id}");
        let paths = rig.head_paths(&root);
        assert!(
            paths.contains(&format!("metadata/{id}.metadata.md")),
            "{paths:?}"
        );
        assert!(
            paths.contains(&"provenance/v1.jsonld".to_string()),
            "{paths:?}"
        );
        let only = |p: &String| p.starts_with("metadata/") || p.starts_with("provenance/");
        assert!(paths.iter().all(only), "{paths:?}");
        assert_eq!(&aggregate_record(&rig, id), record);
    }
    assert_eq!(rig.versions(&format!("aggregates/{collection}")), 1);
    let snapshot_paths = rig.head_paths(SNAPSHOT_ROOT);
    assert!(
        snapshot_paths.iter().all(|p| !p.starts_with("provenance/")),
        "a snapshot version carries no PROV-O record: {snapshot_paths:?}"
    );
}

#[test]
fn an_upload_writes_the_file_object_with_its_parent_and_no_version_of_its_folder() {
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    assert_eq!(
        file_record(&rig, &file).item().parent_id(),
        Some(folder.as_str())
    );
    assert_eq!(rig.versions(&format!("aggregates/{folder}")), 1);
    assert_eq!(rig.versions(&format!("aggregates/{collection}")), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
    assert_eq!(
        index.home_collection(file.as_str()),
        Some(collection.as_str())
    );
    assert_eq!(
        index.logical_path(file.as_str()).as_deref(),
        Some("Letters/a.jpg")
    );
    let DerivedEntity::File(entity) = derived(&rig, &EntryKind::File, file.as_str()) else {
        panic!("not a file entity");
    };
    assert_eq!(entity.parent_id.as_deref(), Some(folder.as_str()));
    assert_eq!(entity.version, "v1");
}

#[test]
fn each_parent_refusal_stages_nothing_and_is_journaled_once() {
    let rig = Rig::new();
    let (mut index, collection, folder, list) = organised(&rig);
    let inner = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&inner, TYPE_FOLDER, "Inner", Some(&folder)));
    write(&rig, &mut index, &item, "op-inner").unwrap().unwrap();
    let before = Rig::dump(&rig.root);
    let new_folder = |parent: Option<&str>| {
        ItemRecord::Aggregate(aggregate(&uuid(2, 9), TYPE_FOLDER, "New", parent))
    };
    let cases: Vec<(ItemRecord, ParentRefusal)> = vec![
        (new_folder(Some(&uuid(2, 404))), ParentRefusal::NotFound),
        (
            new_folder(Some(OTHER_LIBRARY_AGGREGATE)),
            ParentRefusal::NotAllowed,
        ),
        (new_folder(Some(LIB)), ParentRefusal::NotAllowed),
        (new_folder(Some(&list)), ParentRefusal::NotAllowed),
        (new_folder(Some(&uuid(2, 9))), ParentRefusal::NotAllowed),
        (new_folder(None), ParentRefusal::NotAllowed),
        (
            ItemRecord::Aggregate(aggregate(
                &uuid(1, 9),
                TYPE_COLLECTION,
                "C",
                Some(&collection),
            )),
            ParentRefusal::NotAllowed,
        ),
        (
            ItemRecord::Aggregate(aggregate(&folder, TYPE_FOLDER, "Letters", Some(&inner))),
            ParentRefusal::Cycle,
        ),
    ];
    for (item, refusal) in cases {
        let result = write(&rig, &mut index, &item, "op-refused");
        assert_refused(&rig, result, refusal, &before);
    }
    assert_eq!(ParentRefusal::NotFound.code(), "parent_not_found");
    assert_eq!(ParentRefusal::NotAllowed.code(), "parent_not_allowed");
    assert_eq!(ParentRefusal::Cycle.code(), "parent_cycle");
    assert_eq!(ParentRefusal::TooDeep.code(), "parent_too_deep");
}

#[test]
fn a_file_may_not_have_a_file_or_no_parent() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let other = upload(&rig, &mut index, 2, "b.jpg", &folder);
    let before = Rig::dump(&rig.root);
    for parent in [Some(other.as_str()), None] {
        let mut record = file_record(&rig, &file);
        record.item_mut().set_parent_id(parent).unwrap();
        let result = write(&rig, &mut index, &file_item(&file, record), "op-refused");
        assert_refused(&rig, result, ParentRefusal::NotAllowed, &before);
    }
}

#[test]
fn a_chain_of_seventeen_parents_is_refused_as_too_deep() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    let mut parent = collection.clone();
    for n in 0..15 {
        let id = uuid(5, n);
        let item = ItemRecord::Aggregate(aggregate(&id, TYPE_FOLDER, "Deep", Some(&parent)));
        write(&rig, &mut index, &item, "op-deep").unwrap().unwrap();
        parent = id;
    }
    let sixteen = upload(&rig, &mut index, 16, "sixteen.jpg", &parent);
    assert_eq!(index.parents(sixteen.as_str()).len(), 16);
    let before = Rig::dump(&rig.root);
    let file = FileId::new(uuid(4, 17)).unwrap();
    let deepest = uuid(5, 99);
    let item = ItemRecord::Aggregate(aggregate(&deepest, TYPE_FOLDER, "Deeper", Some(&parent)));
    write(&rig, &mut index, &item, "op-deeper")
        .unwrap()
        .unwrap();
    let guard = rig.guard("op-refused");
    let refused = guard.checked_parent(
        &index,
        file.as_str(),
        &EntryKind::File,
        Some(deepest.as_str()),
    );
    assert!(
        matches!(refused, Err(ProfileError::Parent(ParentRefusal::TooDeep))),
        "{refused:?}"
    );
    assert_eq!(rig.journal.take().len(), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 0);
    // Moving a folder is refused when what is beneath it would end up too deep.
    let mut top = aggregate_record(&rig, &uuid(5, 0));
    let shallow = uuid(5, 200);
    let item = ItemRecord::Aggregate(aggregate(
        &shallow,
        TYPE_FOLDER,
        "Shallow",
        Some(&collection),
    ));
    write(&rig, &mut index, &item, "op-shallow")
        .unwrap()
        .unwrap();
    top.item_mut().set_parent_id(Some(&shallow)).unwrap();
    let after_setup = Rig::dump(&rig.root);
    assert_ne!(before, after_setup);
    let result = write(&rig, &mut index, &ItemRecord::Aggregate(top), "op-refused");
    assert_refused(&rig, result, ParentRefusal::TooDeep, &after_setup);
}

/// A library with the folders "Letters" and "Other" in one collection and a file in
/// "Letters": the index, the two folders and the file.
fn two_folders(rig: &Rig) -> (LibraryIndex, String, String, FileId) {
    let (mut index, collection, folder, _) = organised(rig);
    let file = upload(rig, &mut index, 1, "a.jpg", &folder);
    let other = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&other, TYPE_FOLDER, "Other", Some(&collection)));
    write_ok(rig, &mut index, &item, "op-other");
    (index, folder, other, file)
}

#[test]
fn moving_a_file_writes_exactly_one_version_of_that_file() {
    let rig = Rig::new();
    let (mut index, _, other, file) = two_folders(&rig);
    let before = object_versions(&rig);
    let mut record = file_record(&rig, &file);
    record.item_mut().set_parent_id(Some(&other)).unwrap();
    let receipt = write_ok(&rig, &mut index, &file_item(&file, record), "op-move-file");
    let records_only = |path: &String| path.ends_with(".metadata.md");
    assert!(
        receipt.written.iter().all(records_only),
        "no bytes are rewritten"
    );
    let mut expected = before;
    *expected.get_mut(&file_object_root(&file).unwrap()).unwrap() += 1;
    assert_eq!(
        object_versions(&rig),
        expected,
        "one version, of the moved file only"
    );
    let path = index.logical_path(file.as_str());
    assert_eq!(path.as_deref(), Some("Other/a.jpg"));
    assert_eq!(
        file_record(&rig, &file).item().parent_id(),
        Some(other.as_str())
    );
}

#[test]
fn moving_or_renaming_a_folder_writes_exactly_one_version_of_that_folder() {
    let rig = Rig::new();
    let (mut index, folder, other, file) = two_folders(&rig);
    let mut expected = object_versions(&rig);
    let folder_root = format!("aggregates/{folder}");
    let mut moved = aggregate_record(&rig, &folder);
    moved.item_mut().set_parent_id(Some(&other)).unwrap();
    write_ok(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(moved),
        "op-move-folder",
    );
    *expected.get_mut(&folder_root).unwrap() += 1;
    assert_eq!(
        object_versions(&rig),
        expected,
        "one version, of the moved folder only"
    );
    let path = index.logical_path(file.as_str());
    assert_eq!(path.as_deref(), Some("Other/Letters/a.jpg"));
    assert_eq!(
        file_record(&rig, &file).item().parent_id(),
        Some(folder.as_str())
    );
    // A rename is one version of the renamed object too.
    let mut renamed = aggregate_record(&rig, &folder);
    renamed.set_title("Renamed").unwrap();
    write_ok(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(renamed),
        "op-rename",
    );
    *expected.get_mut(&folder_root).unwrap() += 1;
    assert_eq!(object_versions(&rig), expected);
    let path = index.logical_path(file.as_str());
    assert_eq!(path.as_deref(), Some("Other/Renamed/a.jpg"));
    // Writing the same record again writes nothing.
    let same = ItemRecord::Aggregate(aggregate_record(&rig, &folder));
    assert!(write(&rig, &mut index, &same, "op-same").unwrap().is_none());
    assert_eq!(object_versions(&rig), expected);
}

#[test]
fn hide_delete_restore_and_reorder_each_write_one_version_of_that_object() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let root = file_object_root(&file).unwrap();
    let folder_root = format!("aggregates/{folder}");
    let steps: [&dyn Fn(&mut FileRecord); 5] = [
        &|r| r.item_mut().set_hidden(true),
        &|r| r.item_mut().set_hidden(false),
        &|r| r.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap(),
        &|r| r.item_mut().clear_deleted(),
        &|r| r.item_mut().set_order_key(Some("V")).unwrap(),
    ];
    for (n, step) in steps.iter().enumerate() {
        let mut record = file_record(&rig, &file);
        step(&mut record);
        write(
            &rig,
            &mut index,
            &file_item(&file, record),
            &format!("op-{n}"),
        )
        .unwrap()
        .unwrap();
        assert_eq!(rig.versions(&root), n + 2);
        assert_eq!(rig.versions(&folder_root), 1);
    }
    let record = file_record(&rig, &file);
    assert_eq!(record.item().order_key(), Some("V"));
    assert_eq!(record.item().parent_id(), Some(folder.as_str()));
    // The same five changes of a folder each write one version of that folder.
    for (n, change) in ["hide", "unhide", "delete", "restore", "reorder"]
        .iter()
        .enumerate()
    {
        let mut record = aggregate_record(&rig, &folder);
        match *change {
            "hide" => record.item_mut().set_hidden(true),
            "unhide" => record.item_mut().set_hidden(false),
            "delete" => record
                .item_mut()
                .set_deleted(DELETED_AT, PURGE_AFTER)
                .unwrap(),
            "restore" => record.item_mut().clear_deleted(),
            _ => record.item_mut().set_order_key(Some("b")).unwrap(),
        }
        write(&rig, &mut index, &ItemRecord::Aggregate(record), change)
            .unwrap()
            .unwrap();
        assert_eq!(rig.versions(&folder_root), n + 2);
        assert_eq!(rig.versions(&root), 6);
    }
}

/// The earlier dates of the file that is deleted before its folder.
const OWN: (&str, &str) = ("2026-12-01T00:00:00Z", "2026-12-31T00:00:00Z");

/// The deleted state of [`OWN`].
fn own_state() -> DeletedState {
    DeletedState {
        deleted_at: OWN.0.into(),
        purge_after: OWN.1.into(),
    }
}

/// A folder "Letters" holding a folder "Inner" with two files, one of them deleted earlier
/// on its own; then "Letters" is deleted. Answers the index, "Letters", "Inner", the file
/// that was kept and the one deleted earlier.
fn deleted_folder(rig: &Rig) -> (LibraryIndex, String, String, FileId, FileId) {
    let (mut index, _, folder, _) = organised(rig);
    let inner = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&inner, TYPE_FOLDER, "Inner", Some(&folder)));
    write_ok(rig, &mut index, &item, "op-inner");
    let kept = upload(rig, &mut index, 1, "kept.jpg", &inner);
    let early = upload(rig, &mut index, 2, "early.jpg", &inner);
    let mut record = file_record(rig, &early);
    record.item_mut().set_deleted(OWN.0, OWN.1).unwrap();
    write_ok(rig, &mut index, &file_item(&early, record), "op-early");
    let before = object_versions(rig);
    let mut gone = aggregate_record(rig, &folder);
    gone.item_mut()
        .set_deleted(DELETED_AT, PURGE_AFTER)
        .unwrap();
    write_ok(rig, &mut index, &ItemRecord::Aggregate(gone), "op-delete");
    let mut expected = before;
    *expected.get_mut(&format!("aggregates/{folder}")).unwrap() += 1;
    assert_eq!(object_versions(rig), expected, "no version of a descendant");
    (index, folder, inner, kept, early)
}

/// The effective deleted state of `file` in its snapshot entity, and its own.
fn snapshot_states(rig: &Rig, file: &FileId) -> (Option<DeletedState>, Option<DeletedState>) {
    let DerivedEntity::File(entity) = derived(rig, &EntryKind::File, file.as_str()) else {
        panic!("not a file entity");
    };
    (entity.effective_deleted, entity.deleted)
}

#[test]
fn items_beneath_a_deleted_folder_read_as_deleted_with_its_dates() {
    let rig = Rig::new();
    let (index, _, inner, kept, early) = deleted_folder(&rig);
    assert_eq!(index.effective_deleted(kept.as_str()), Some(deleted()));
    assert_eq!(index.effective_deleted(&inner), Some(deleted()));
    // An item deleted before its ancestor keeps its own, earlier dates.
    assert_eq!(index.effective_deleted(early.as_str()), Some(own_state()));
    // The effective state is in the snapshot and never in a descendant's record.
    assert_eq!(snapshot_states(&rig, &kept), (Some(deleted()), None));
    assert_eq!(
        snapshot_states(&rig, &early),
        (Some(own_state()), Some(own_state()))
    );
    assert_eq!(file_record(&rig, &kept).item().deleted(), None);
    assert_eq!(aggregate_record(&rig, &inner).item().deleted(), None);
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
}

#[test]
fn restoring_a_deleted_folder_clears_only_its_own_state() {
    let rig = Rig::new();
    let (mut index, folder, inner, kept, early) = deleted_folder(&rig);
    let before = object_versions(&rig);
    let mut restored = aggregate_record(&rig, &folder);
    restored.item_mut().clear_deleted();
    write_ok(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(restored),
        "op-restore",
    );
    let mut expected = before;
    *expected.get_mut(&format!("aggregates/{folder}")).unwrap() += 1;
    assert_eq!(
        object_versions(&rig),
        expected,
        "one version, of the restored folder"
    );
    assert_eq!(index.effective_deleted(kept.as_str()), None);
    assert_eq!(index.effective_deleted(&inner), None);
    assert_eq!(index.effective_deleted(early.as_str()), Some(own_state()));
    assert_eq!(snapshot_states(&rig, &kept), (None, None));
    assert_eq!(
        snapshot_states(&rig, &early),
        (Some(own_state()), Some(own_state()))
    );
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
}

#[test]
fn a_deleted_file_keeps_its_parent_after_the_parent_is_deleted() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let mut record = file_record(&rig, &file);
    record
        .item_mut()
        .set_deleted(DELETED_AT, PURGE_AFTER)
        .unwrap();
    write(
        &rig,
        &mut index,
        &file_item(&file, record),
        "op-delete-file",
    )
    .unwrap()
    .unwrap();
    let mut gone = aggregate_record(&rig, &folder);
    gone.item_mut()
        .set_deleted("2026-12-13T00:00:00Z", "2027-01-12T00:00:00Z")
        .unwrap();
    write(
        &rig,
        &mut index,
        &ItemRecord::Aggregate(gone),
        "op-delete-folder",
    )
    .unwrap()
    .unwrap();
    let record = file_record(&rig, &file);
    assert_eq!(record.item().parent_id(), Some(folder.as_str()));
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 2);
    assert_eq!(index.effective_deleted(file.as_str()), Some(deleted()));
}

#[test]
fn a_virtual_collection_lists_a_file_that_keeps_its_one_parent() {
    let rig = Rig::new();
    let (mut index, _, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let gone = uuid(4, 404);
    let mut record = aggregate_record(&rig, &list);
    record
        .set_members(vec![gone.clone(), file.as_str().to_string()])
        .unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(record), "op-list")
        .unwrap()
        .unwrap();
    assert_eq!(rig.versions(&format!("aggregates/{list}")), 2);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
    assert_eq!(
        file_record(&rig, &file).item().parent_id(),
        Some(folder.as_str())
    );
    // A listed member whose object is gone is skipped, never a failure.
    assert_eq!(index.listed_members(&list), [file.as_str()]);
    let kind = EntryKind::Aggregate(TYPE_VIRTUAL_COLLECTION.into());
    let DerivedEntity::Aggregate(entity) = derived(&rig, &kind, &list) else {
        panic!("not an aggregate entity");
    };
    assert_eq!(entity.members, [file.as_str()]);
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
    // The stale identifier is dropped the next time the record is written.
    let mut next = aggregate_record(&rig, &list);
    assert_eq!(next.members(), [gone.clone(), file.as_str().to_string()]);
    next.set_title("Best of").unwrap();
    let pruned = index.without_gone_members(next).unwrap();
    assert_eq!(pruned.members(), [file.as_str().to_string()]);
    assert_eq!(MAX_MEMBERS, 100_000);
}

#[test]
fn derived_facts_follow_the_parent_chain() {
    let rig = Rig::new();
    let (mut index, collection, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "photo.jpg", &folder);
    let top = upload(&rig, &mut index, 2, "top.jpg", &collection);
    assert_eq!(
        index.home_collection(file.as_str()),
        Some(collection.as_str())
    );
    assert_eq!(index.home_collection(&folder), Some(collection.as_str()));
    assert_eq!(
        index.home_collection(&collection),
        Some(collection.as_str())
    );
    assert_eq!(index.home_collection(&list), None);
    assert_eq!(index.logical_path(top.as_str()).as_deref(), Some("top.jpg"));
    assert_eq!(index.logical_path(&folder).as_deref(), Some("Letters"));
    // The same logical path is numbered among the children of one parent, deleted ones too.
    let free = |index: &LibraryIndex, name: &str, kind| index.free_name(Some(&folder), name, kind);
    assert_eq!(free(&index, "new.jpg", ItemKind::File).unwrap(), "new.jpg");
    assert_eq!(
        free(&index, "photo.jpg", ItemKind::File).unwrap(),
        "photo-1.jpg"
    );
    let mut record = file_record(&rig, &file);
    record
        .item_mut()
        .set_deleted(DELETED_AT, PURGE_AFTER)
        .unwrap();
    write(&rig, &mut index, &file_item(&file, record), "op-delete").unwrap();
    assert_eq!(
        free(&index, "photo.jpg", ItemKind::File).unwrap(),
        "photo-1.jpg"
    );
    upload(&rig, &mut index, 3, "photo-1.jpg", &folder);
    assert_eq!(
        free(&index, "photo.jpg", ItemKind::File).unwrap(),
        "photo-2.jpg"
    );
    assert_eq!(
        index
            .free_name(Some(&collection), "Letters", ItemKind::Folder)
            .unwrap(),
        "Letters-1"
    );
    assert_eq!(
        index
            .free_name(Some(&collection), "photo.jpg", ItemKind::File)
            .unwrap(),
        "photo.jpg",
        "another parent's children do not count"
    );
}

#[test]
fn a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone() {
    let rig = Rig::new();
    let (mut index, _, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let mut record = aggregate_record(&rig, &list);
    record.set_members(vec![file.as_str().to_string()]).unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(record), "op-list").unwrap();
    let before = rig.snapshot_files();
    assert_eq!(before.len(), 5);
    // Unchanged: nothing is written and nothing is journaled.
    let same = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-0"))).unwrap();
    assert!(same.receipt.is_none() && !same.disagreed);
    assert!(rig.journal.take().is_empty());
    // Altered: a stale entity, a missing one and one of no object.
    let model = snapshot_model(&rig);
    let mut delta = SnapshotDelta::default();
    let path = entity_path(&EntryKind::File, file.as_str()).unwrap();
    delta.puts.insert(path.clone(), b"{\"schema\":2}".to_vec());
    delta.puts.insert(
        format!("files/{}.json", uuid(4, 404)),
        before[&path].clone(),
    );
    delta.removes.insert(format!("aggregates/{folder}.json"));
    let meta = VersionMeta::new("2026-12-12T00:00:02Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta))
        .unwrap()
        .unwrap();
    assert_ne!(rig.snapshot_files(), before);
    let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-1"))).unwrap();
    assert!(rebuilt.disagreed && rebuilt.receipt.is_some());
    assert_eq!(rig.snapshot_files(), before, "the object wins");
    assert_eq!(rebuilt.index, index);
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].operation, "library.snapshot.rebuild");
    assert_eq!(
        journaled[0].error_code.as_deref(),
        Some("snapshot_disagreed")
    );
    assert_eq!(journaled[0].operation_id.as_deref(), Some("op-rebuild-1"));
    // Deleted: the snapshot object is made again and equals the one before.
    rig.delete_prefix("snapshot/");
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    let remade = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-2"))).unwrap();
    assert!(remade.disagreed);
    assert_eq!(rig.snapshot_files(), before);
    assert_eq!(rig.journal.take().len(), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
}

#[test]
fn a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation() {
    let rig = Rig::new();
    let (index, collection, folder, _) = organised(&rig);
    let before = rig.snapshot_files();
    let snapshot_versions = rig.versions(SNAPSHOT_ROOT);
    // The object version is committed; the host stops before the snapshot.
    let mut moved = aggregate_record(&rig, &folder);
    moved.set_title("Moved").unwrap();
    let options = CommitOptions {
        message: Some(message("op-crashed")),
        ..CommitOptions::default()
    };
    let item = ItemRecord::Aggregate(moved);
    ready(
        rig.profile()
            .commit_item(&index, &item, &options, &rig.guard("op-crashed")),
    )
    .unwrap()
    .unwrap();
    let created = uuid(2, 7);
    let item = ItemRecord::Aggregate(aggregate(&created, TYPE_FOLDER, "New", Some(&collection)));
    ready(
        rig.profile()
            .commit_item(&index, &item, &options, &rig.guard("op-crashed")),
    )
    .unwrap()
    .unwrap();
    assert_eq!(rig.snapshot_files(), before, "the snapshot is stale");
    let pending = ready(rig.profile().pending()).unwrap();
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].operation_id.as_deref(), Some("op-crashed"));
    let ids: BTreeSet<&str> = pending[0].objects.iter().map(String::as_str).collect();
    assert_eq!(ids, BTreeSet::from([folder.as_str(), created.as_str()]));
    // The resume writes one snapshot version, under the same operation ID.
    let resumed = ready(rig.profile().resume(None)).unwrap();
    assert_eq!(resumed.len(), 1);
    assert_eq!(rig.versions(SNAPSHOT_ROOT), snapshot_versions + 1);
    let snapshot = ready(Object::open(&rig.root, SNAPSHOT_ROOT)).unwrap();
    let message = snapshot.history().last().unwrap().message.clone().unwrap();
    assert!(
        message.contains("\"operation_id\":\"op-crashed\""),
        "{message}"
    );
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
    assert_eq!(rebuilt.index.get(&folder).unwrap().name, "Moved");
    // Once: a second resume has nothing to do.
    assert!(ready(rig.profile().pending()).unwrap().is_empty());
    assert!(ready(rig.profile().resume(None)).unwrap().is_empty());
    assert_eq!(rig.versions(SNAPSHOT_ROOT), snapshot_versions + 1);
}

#[test]
fn a_change_of_many_objects_is_committed_as_the_whole_derived_state() {
    use filesquid_api::canonical::profile::MAX_STAGED_ENTITIES;
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    // Another file of the snapshot object that is no entity file is carried over.
    let mut other = SnapshotDelta::default();
    other
        .puts
        .insert("namespaces.md".into(), b"registry".to_vec());
    alter_snapshot(&rig, &other);
    let mut changed = BTreeSet::new();
    for n in 0..=MAX_STAGED_ENTITIES as u32 {
        let name = format!("file-{n}.jpg");
        let (_, ids) = commit_upload(&rig, &mut index, (n, &name), &folder, "op-import");
        changed.extend(ids);
    }
    let before = rig.versions(SNAPSHOT_ROOT);
    let stamp = rig.guard("op-import").stamp(None);
    let receipt = ready(rig.profile().sync_snapshot(&index, &changed, &stamp)).unwrap();
    assert_eq!(receipt.unwrap().written.len(), MAX_STAGED_ENTITIES + 1);
    assert_eq!(
        rig.versions(SNAPSHOT_ROOT),
        before + 1,
        "one snapshot version"
    );
    assert_eq!(index.snapshot_files().unwrap(), rig.snapshot_files());
    assert!(rig
        .head_paths(SNAPSHOT_ROOT)
        .contains(&"namespaces.md".to_string()));
    assert!(
        Rig::dump(&rig.staging).is_empty(),
        "the staged tree is cleared"
    );
    // Deleting the collection changes every entity beneath it, again in one version.
    let mut gone = aggregate_record(&rig, &collection);
    gone.item_mut()
        .set_deleted(DELETED_AT, PURGE_AFTER)
        .unwrap();
    write_ok(&rig, &mut index, &ItemRecord::Aggregate(gone), "op-delete");
    assert_eq!(rig.versions(SNAPSHOT_ROOT), before + 2);
    assert_eq!(index.snapshot_files().unwrap(), rig.snapshot_files());
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(
        rebuilt.index.snapshot_files().unwrap(),
        rig.snapshot_files()
    );
    assert!(rig
        .head_paths(SNAPSHOT_ROOT)
        .contains(&"namespaces.md".to_string()));
}

/// Commit `delta` to the rig's snapshot object as another writer would.
fn alter_snapshot(rig: &Rig, delta: &SnapshotDelta) {
    let model = snapshot_model(rig);
    let meta = VersionMeta::new("2026-12-12T00:00:02Z");
    let commit = commit_snapshot(&model, &OwnerReadable, delta, meta);
    ready(commit).unwrap().unwrap();
}

/// The fixed reason of a decode failure.
fn decode_reason<T: std::fmt::Debug>(result: Result<T, ProfileError>) -> String {
    match result {
        Err(ProfileError::Canonical(CanonicalError::Decode { reason, .. })) => reason,
        other => panic!("not a decode failure: {other:?}"),
    }
}

#[test]
fn an_entity_file_over_the_read_bound_is_refused_unread_and_replaced_by_a_rebuild() {
    let rig = Rig::new();
    organised(&rig);
    let before = rig.snapshot_files();
    let mut delta = SnapshotDelta::default();
    let stray = format!("files/{}.json", uuid(4, 404));
    delta.puts.insert(stray, vec![b' '; (1 << 20) + 1]);
    delta
        .puts
        .insert("library.json".into(), vec![b' '; (1 << 20) + 1]);
    alter_snapshot(&rig, &delta);
    let reason = decode_reason(ready(rig.profile().read_derived()));
    assert_eq!(reason, "the file is larger than its read bound");
    let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild"))).unwrap();
    assert!(rebuilt.disagreed);
    assert_eq!(rig.snapshot_files(), before);
    assert_eq!(rig.journal.take().len(), 1);
}

#[test]
fn a_snapshot_entity_that_does_not_match_its_digest_is_refused_with_a_fixed_reason() {
    let rig = Rig::new();
    organised(&rig);
    let stored = Rig::dump(&rig.root);
    let is_library = |key: &&String| key.starts_with("snapshot/") && key.ends_with("/library.json");
    let key = stored
        .keys()
        .find(is_library)
        .expect("the library entity's content");
    let key = StorageKey::new(key).unwrap();
    ready(
        rig.root
            .put(&key, b"{\"schema\": 2, \"title\": \"Private\"}"),
    )
    .unwrap();
    let reason = decode_reason(ready(rig.profile().read_derived()));
    assert_eq!(reason, "content does not match its digest");
    assert!(!reason.contains("Private"));
    let rebuild = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild")));
    assert_eq!(decode_reason(rebuild), "content does not match its digest");
}

/// A storage root in the earlier layout: a snapshot object and no library aggregate.
fn snapshot_only_rig() -> Rig {
    let rig = Rig::new();
    let area = StagingArea::new(&rig.staging, "old/snapshot").unwrap();
    let id = format!("urn:uuid:{LIB}");
    let model = ChangeModel::new(&rig.root, &rig.leases, "desktop", SNAPSHOT_ROOT, id, area);
    let mut delta = SnapshotDelta::default();
    delta
        .puts
        .insert("library.json".into(), b"{\"schema\":1}".to_vec());
    let meta = VersionMeta::new("2026-10-19T00:00:00Z");
    let commit = commit_snapshot(&model, &OwnerReadable, &delta, meta);
    ready(commit).unwrap().unwrap();
    rig
}

#[test]
fn a_snapshot_only_storage_root_is_refused_and_left_unchanged() {
    let rig = snapshot_only_rig();
    let before = Rig::dump(&rig.root);
    let refused = ready(rig.profile().check_layout(&rig.guard("op-open")));
    let error = refused.unwrap_err();
    assert!(
        matches!(error, ProfileError::LayoutUnsupported),
        "{error:?}"
    );
    assert_eq!(error.kind(), "conflict");
    assert_eq!(error.code(), "library_layout_unsupported");
    assert!(
        error.message().contains("development build"),
        "{}",
        error.message()
    );
    assert!(
        error.message().contains("created again"),
        "{}",
        error.message()
    );
    assert_eq!(Rig::dump(&rig.root), before, "byte for byte unchanged");
    assert!(Rig::dump(&rig.staging).is_empty(), "nothing is staged");
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    let code = journaled[0].error_code.as_deref();
    assert_eq!(code, Some("library_layout_unsupported"));
    assert_eq!(journaled[0].outcome, Outcome::Failed);
    assert_eq!(journaled[0].operation_id.as_deref(), Some("op-open"));
}

#[test]
fn nothing_reads_converts_or_repairs_a_snapshot_only_storage_root() {
    let rig = snapshot_only_rig();
    let before = Rig::dump(&rig.root);
    let options = CommitOptions::default();
    let guard = rig.guard("op-create");
    let create = ready(
        rig.profile()
            .create_library("New", creation(), &options, &guard),
    );
    assert!(
        matches!(create, Err(ProfileError::LayoutUnsupported)),
        "{create:?}"
    );
    let rebuild = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild")));
    assert!(
        matches!(rebuild, Err(ProfileError::LayoutUnsupported)),
        "{rebuild:?}"
    );
    let pending = ready(rig.profile().pending());
    assert!(
        matches!(pending, Err(ProfileError::LayoutUnsupported)),
        "{pending:?}"
    );
    let mut index = LibraryIndex::new(LIB);
    let item = ItemRecord::Aggregate(aggregate(&uuid(1, 1), TYPE_COLLECTION, "New", None));
    let written = write(&rig, &mut index, &item, "op-write");
    assert!(
        matches!(written, Err(ProfileError::LayoutUnsupported)),
        "{written:?}"
    );
    let resume = ready(rig.profile().resume(None));
    assert!(
        matches!(resume, Err(ProfileError::LayoutUnsupported)),
        "{resume:?}"
    );
    assert_eq!(Rig::dump(&rig.root), before, "byte for byte unchanged");
    assert!(Rig::dump(&rig.staging).is_empty(), "nothing is staged");
}

#[test]
fn a_new_storage_root_and_one_in_the_aggregate_layout_are_accepted() {
    let fresh = Rig::new();
    ready(fresh.profile().check_layout(&fresh.guard("op-open"))).unwrap();
    fresh.library();
    ready(fresh.profile().check_layout(&fresh.guard("op-open"))).unwrap();
    assert!(fresh.journal.take().is_empty());
}

#[test]
fn the_index_alone_answers_the_hierarchy_rules() {
    let mut index = LibraryIndex::new(LIB);
    let entry = |id: &str, kind: &str, parent: Option<&str>| Entry {
        id: id.into(),
        kind: EntryKind::Aggregate(kind.into()),
        name: kind.into(),
        parent_id: parent.map(str::to_string),
        hidden: false,
        deleted: None,
        order: None,
        members: Vec::new(),
        creation: None,
        retention_days: None,
        version: "v1".into(),
    };
    index.apply(entry("c", TYPE_COLLECTION, None));
    index.apply(entry("series", "series", Some("c")));
    index.apply(entry("album", "album", Some("series")));
    let none = |_: &str| false;
    let folder = EntryKind::Aggregate(TYPE_FOLDER.into());
    // The vocabulary of types is open: an aggregate of a further type may be a parent of one.
    let album = EntryKind::Aggregate("album".into());
    assert_eq!(
        index.check_parent("x", &album, Some("series"), &none),
        Ok(())
    );
    // A file's and a folder's parent is a collection or a folder.
    assert_eq!(
        index.check_parent("f", &EntryKind::File, Some("album"), &none),
        Err(ParentRefusal::NotAllowed)
    );
    assert_eq!(
        index.check_parent("d", &folder, Some("series"), &none),
        Err(ParentRefusal::NotAllowed)
    );
    assert_eq!(index.check_parent("d", &folder, Some("c"), &none), Ok(()));
    assert_eq!(
        index.check_parent(
            "series",
            &EntryKind::Aggregate("series".into()),
            Some("album"),
            &none
        ),
        Err(ParentRefusal::Cycle)
    );
    assert_eq!(index.home_collection("album"), Some("c"));
    assert_eq!(index.children(Some("c")), ["series"]);
    assert_eq!(index.subtree("c"), ["series", "album"]);
    // A chain that loops in stored data stops at the bound.
    index.apply(entry("loop-a", TYPE_FOLDER, Some("loop-b")));
    index.apply(entry("loop-b", TYPE_FOLDER, Some("loop-a")));
    assert!(index.parents("loop-a").len() <= MAX_PARENT_DEPTH + 1);
    assert_eq!(index.home_collection("loop-a"), None);
    assert_eq!(index.effective_deleted("loop-a"), None);
}

/// A folder entry named `name` under `parent`, for the pure index tests.
fn folder_entry(id: &str, name: &str, parent: Option<&str>) -> Entry {
    let mut record = aggregate(&uuid(2, 1), TYPE_FOLDER, "x", None);
    record.item_mut().set_parent_id(None).unwrap();
    Entry {
        id: id.into(),
        name: name.into(),
        parent_id: parent.map(str::to_string),
        ..Entry::of_aggregate(&record, "v1")
    }
}

#[test]
fn a_read_of_the_objects_reports_parent_links_the_rules_refuse() {
    let rig = Rig::new();
    let (mut index, folder, other, _) = two_folders(&rig);
    // Two writers, each with its own index, move the two folders into each other.
    let mut stale = index.clone();
    let mut first = aggregate_record(&rig, &folder);
    first.item_mut().set_parent_id(Some(&other)).unwrap();
    write_ok(&rig, &mut index, &ItemRecord::Aggregate(first), "op-first");
    let mut second = aggregate_record(&rig, &other);
    second.item_mut().set_parent_id(Some(&folder)).unwrap();
    write_ok(
        &rig,
        &mut stale,
        &ItemRecord::Aggregate(second),
        "op-second",
    );
    let read = ready(rig.profile().read_objects()).unwrap();
    let invalid: BTreeMap<&str, ParentRefusal> = read
        .invalid_links
        .iter()
        .map(|(id, refusal)| (id.as_str(), *refusal))
        .collect();
    // The file beneath the loop has no end to its chain of parents.
    let file = uuid(4, 1);
    let expected = [
        (folder.as_str(), ParentRefusal::Cycle),
        (other.as_str(), ParentRefusal::Cycle),
        (file.as_str(), ParentRefusal::TooDeep),
    ];
    assert_eq!(invalid, BTreeMap::from(expected));
    // A library whose links all pass reports none.
    let sound = Rig::new();
    organised(&sound);
    assert!(ready(sound.profile().read_objects())
        .unwrap()
        .invalid_links
        .is_empty());
}

#[test]
fn one_identifier_for_a_file_and_an_aggregate_is_refused_by_a_read() {
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    let twin = aggregate(&uuid(4, 1), TYPE_FOLDER, "Twin", Some(&collection));
    write_ok(&rig, &mut index, &ItemRecord::Aggregate(twin), "op-twin");
    let mut other = LibraryIndex::new(LIB);
    for entry in index.entries().filter(|entry| entry.id != uuid(4, 1)) {
        other.apply(entry.clone());
    }
    commit_upload(&rig, &mut other, (1, "a.jpg"), &folder, "op-upload");
    let reason = decode_reason(ready(rig.profile().read_objects()));
    assert_eq!(reason, "identifier names two objects");
}

#[test]
fn an_object_outside_the_layout_is_reported_and_not_read() {
    let rig = Rig::new();
    organised(&rig);
    let area = StagingArea::new(&rig.staging, "test/stray").unwrap();
    let model = ChangeModel::new(
        &rig.root,
        &rig.leases,
        "desktop",
        "other/x",
        "urn:example:x",
        area,
    );
    let mut delta = SnapshotDelta::default();
    delta.puts.insert("a.txt".into(), b"a".to_vec());
    let meta = VersionMeta::new("2026-12-12T00:00:02Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta))
        .unwrap()
        .unwrap();
    let read = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(read.other_roots, ["other/x"]);
    assert_eq!(read.index.len(), 4);
}

#[test]
fn a_stored_snapshot_of_another_library_or_with_a_repeated_identifier_is_refused() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let files = index.snapshot_files().unwrap();
    assert_eq!(
        LibraryIndex::from_snapshot(LIB, &files).unwrap().len(),
        index.len()
    );
    let foreign = LibraryIndex::from_snapshot(OTHER_LIBRARY_AGGREGATE, &files);
    assert_eq!(
        decode_reason(foreign.map_err(ProfileError::from)),
        "library entity is of another library"
    );
    let mut twice = files.clone();
    let mut twin = folder_entry(file.as_str(), "Twin", Some(&folder));
    twin.version = "v1".into();
    let mut with_twin = LibraryIndex::new(LIB);
    with_twin.apply(twin);
    let (path, bytes) = with_twin
        .snapshot_files()
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    twice.insert(path, bytes);
    let repeated = LibraryIndex::from_snapshot(LIB, &twice);
    assert_eq!(
        decode_reason(repeated.map_err(ProfileError::from)),
        "identifier names two entities"
    );
}

#[test]
fn a_title_that_is_no_path_segment_gives_no_logical_path() {
    let mut index = LibraryIndex::new(LIB);
    let mut collection = folder_entry("c", "Summer", None);
    collection.kind = EntryKind::Aggregate(TYPE_COLLECTION.into());
    index.apply(collection);
    index.apply(folder_entry("ok", "Letters", Some("c")));
    index.apply(folder_entry("slash", "a/b", Some("c")));
    index.apply(folder_entry("below", "Inner", Some("slash")));
    index.apply(folder_entry("long", &"x".repeat(600), Some("c")));
    index.apply(folder_entry("deep", &"y".repeat(600), Some("long")));
    assert_eq!(index.logical_path("ok").as_deref(), Some("Letters"));
    assert_eq!(index.logical_path("slash"), None);
    assert_eq!(
        index.logical_path("below"),
        None,
        "an ancestor's title is no segment"
    );
    assert_eq!(index.logical_path("long"), None, "a segment over 255 bytes");
    assert_eq!(index.logical_path("deep"), None);
    assert_eq!(index.home_collection("below"), Some("c"));
}

#[test]
fn removing_a_deleted_aggregate_names_what_was_beneath_it() {
    let mut index = LibraryIndex::new(LIB);
    let mut collection = folder_entry("c", "Summer", None);
    collection.kind = EntryKind::Aggregate(TYPE_COLLECTION.into());
    index.apply(collection);
    let mut gone = folder_entry("gone", "Gone", Some("c"));
    gone.deleted = Some(deleted());
    index.apply(gone);
    index.apply(folder_entry("child", "Child", Some("gone")));
    assert_eq!(index.effective_deleted("child"), Some(deleted()));
    let changed = index.remove("gone");
    assert_eq!(
        changed,
        BTreeSet::from(["gone".to_string(), "child".to_string()])
    );
    assert_eq!(index.effective_deleted("child"), None);
    assert_eq!(
        index.children(Some("gone")),
        ["child"],
        "the child still names its parent"
    );
}

#[test]
fn only_a_canonical_uuid_names_an_object_and_messages_name_the_failure() {
    use filesquid_api::canonical::aggregate::object_uuid;
    assert_eq!(object_uuid(&format!("urn:uuid:{LIB}")), Some(LIB));
    assert_eq!(object_uuid("urn:uuid:not-a-uuid"), None);
    assert_eq!(
        object_uuid(&format!("urn:uuid:{}", LIB.to_uppercase())),
        None
    );
    assert_eq!(object_uuid(LIB), None);
    let conflict = ProfileError::Canonical(CanonicalError::Conflict);
    let unavailable = ProfileError::Canonical(CanonicalError::Unavailable("x".into()));
    let failed = ProfileError::Canonical(CanonicalError::Failed("x".into()));
    assert_eq!(
        (conflict.kind(), unavailable.kind(), failed.kind()),
        ("conflict", "unavailable", "internal")
    );
    let messages = [conflict.message(), unavailable.message(), failed.message()];
    assert!(messages[0] != messages[1] && messages[1] != messages[2] && messages[0] != messages[2]);
    let deep = ProfileError::Parent(ParentRefusal::TooDeep).message();
    assert!(
        !deep.contains("16"),
        "the bound is not repeated as a literal: {deep}"
    );
}
