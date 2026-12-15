//! Step definitions for `library_domain_commands_and_queries_API-S-019.feature`
//! (Task CL-0.2): the library commands and queries of the application layer, driven through
//! `LibraryService` over the reference `MemoryCatalog`.

use crate::library_fixture::{Fixture, DAY_MS, NOW_MS};
use crate::MonitorWorld;
use cucumber::{given, then, when};
use filesquid_api::library::{
    is_uuid_v4, CommandRequest, CommandResult, FileScope, LibraryCatalog, LibraryCommand,
    LibraryError, LibraryQuery, PurgeConfirmation, QueryAnswer, QueryRequest, VisibilityFilter,
};
use filesquid_api::operation::{
    CommandEnvelope, CommandOutcomeKind, ExpectedRevision, OperationId, OperationScope,
};
use filesquid_core::{CollectionId, FileId, VirtualCollectionId};
use std::collections::BTreeMap;

/// Per-scenario state of the library steps.
#[derive(Default)]
pub struct LibraryWorld {
    fx: Option<Fixture>,
    collections: BTreeMap<String, CollectionId>,
    virtuals: BTreeMap<String, VirtualCollectionId>,
    files: Vec<FileId>,
    created: Option<CommandResult>,
    results: Vec<Result<CommandResult, LibraryError>>,
    commits_before: u64,
    listed: Vec<FileId>,
    /// Journal entries and revision before the last command sent under a named operation.
    journal_before: usize,
    revision_before: String,
    /// Requests sent under a named operation ID, for retries.
    sent: BTreeMap<String, CommandRequest>,
}

impl std::fmt::Debug for LibraryWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryWorld")
            .field("files", &self.files)
            .finish()
    }
}

impl LibraryWorld {
    fn fx(&self) -> &Fixture {
        self.fx.as_ref().expect("library fixture")
    }

    fn collection(&self, title: &str) -> CollectionId {
        self.collections
            .get(title)
            .cloned()
            .expect("known collection")
    }

    fn virtual_collection(&self, title: &str) -> VirtualCollectionId {
        self.virtuals
            .get(title)
            .cloned()
            .expect("known virtual collection")
    }

    fn count(&self, scope: FileScope, visibility: VisibilityFilter) -> usize {
        self.fx().list_files(scope, visibility).len()
    }
}

#[given(expr = "a FileSquid application layer with an empty catalog")]
fn empty_catalog(w: &mut MonitorWorld) {
    w.library.fx = Some(Fixture::new());
}

#[when(expr = "the owner creates a library named {string}")]
fn create_library(w: &mut MonitorWorld, name: String) {
    w.library.created = Some(w.library.fx().create_library(&name));
}

#[then(expr = "the library should have a UUID version 4 identifier")]
fn library_has_uuid(w: &mut MonitorWorld) {
    let created = w.library.created.as_ref().expect("created");
    assert!(is_uuid_v4(created.created_id.as_deref().expect("id")));
}

#[then(expr = "opening the library should answer the name {string} at revision {string}")]
fn open_library(w: &mut MonitorWorld, name: String, revision: String) {
    let lib = w
        .library
        .created
        .as_ref()
        .and_then(|c| c.library_id.clone());
    let fx = w.library.fx();
    let request = fx.query(
        1,
        None,
        LibraryQuery::OpenLibrary {
            library_id: lib.expect("library id"),
        },
    );
    let QueryAnswer::Library(state) = fx.service.query(request).expect("open") else {
        panic!("expected a library");
    };
    assert_eq!(state.record.name, name);
    assert_eq!(state.revision, revision);
}

#[given(expr = "a library with a collection {string} holding {int} file(s)")]
fn library_with_files(w: &mut MonitorWorld, title: String, count: usize) {
    let fx = Fixture::with_library();
    let collection = fx.create_collection(&title);
    w.library.files = (0..count)
        .map(|n| fx.add_file_in(&format!("f-{n}"), &collection))
        .collect();
    w.library.collections.insert(title, collection);
    w.library.fx = Some(fx);
}

#[when(expr = "the owner deletes the collection {string}")]
fn delete_collection(w: &mut MonitorWorld, title: String) {
    let w = &mut w.library;
    w.fx().run(LibraryCommand::DeleteCollection {
        library_id: w.fx().library(),
        collection_id: w.collection(&title),
        confirmed: true,
    });
}

#[then(expr = "the library should still list {int} files")]
fn library_lists(w: &mut MonitorWorld, count: usize) {
    assert_eq!(
        w.library
            .count(FileScope::Library, VisibilityFilter::Ordinary),
        count
    );
}

#[then(expr = "no file should be listed outside its home collection")]
fn no_file_outside_home(w: &mut MonitorWorld) {
    let known: Vec<CollectionId> = w.library.collections.values().cloned().collect();
    let fx = w.library.fx();
    for id in fx.list_files(FileScope::Library, VisibilityFilter::Deleted) {
        let entry = fx.catalog.file(&id).expect("read").expect("file");
        assert!(
            known.contains(entry.file.home_collection_id()),
            "every deleted file keeps its home collection"
        );
    }
}

#[then(expr = "every deleted file should keep its home collection {string}")]
fn deleted_keep_home(w: &mut MonitorWorld, title: String) {
    let home = w.library.collection(&title);
    for file in &w.library.files {
        let entry = w
            .library
            .fx()
            .catalog
            .file(file)
            .expect("read")
            .expect("file");
        assert_eq!(entry.file.home_collection_id(), &home);
        assert!(entry.state.deletion.is_some());
    }
}

#[given(expr = "the owner deleted the first file a day earlier")]
fn deleted_first_earlier(w: &mut MonitorWorld) {
    let w = &mut w.library;
    w.fx().run_at(
        NOW_MS - DAY_MS,
        LibraryCommand::DeleteFiles {
            library_id: w.fx().library(),
            file_ids: vec![w.files[0].clone()],
        },
    );
}

#[then(expr = "the first file should keep its earlier deletion times")]
fn first_kept_times(w: &mut MonitorWorld) {
    let entry = w
        .library
        .fx()
        .catalog
        .file(&w.library.files[0])
        .expect("read")
        .expect("file");
    let deletion = entry.state.deletion.expect("deleted");
    assert_eq!(deletion.deleted_at_ms, NOW_MS - DAY_MS);
    assert_eq!(deletion.purge_after_ms, NOW_MS - DAY_MS + 30 * DAY_MS);
}

#[then(expr = "the second file should be deleted now, to be purged {int} days later")]
fn second_deleted_now(w: &mut MonitorWorld, days: i64) {
    let entry = w
        .library
        .fx()
        .catalog
        .file(&w.library.files[1])
        .expect("read")
        .expect("file");
    let deletion = entry.state.deletion.expect("deleted");
    assert_eq!(deletion.deleted_at_ms, NOW_MS);
    assert_eq!(deletion.purge_after_ms, NOW_MS + days * DAY_MS);
}

#[given(expr = "the library keeps deleted files for {int} days")]
fn library_retention(w: &mut MonitorWorld, days: u32) {
    let fx = w.library.fx();
    fx.catalog
        .set_retention_days(&fx.library(), Some(days))
        .expect("retention");
}

#[given(expr = "the file is a member of the virtual collections {string} and {string}")]
fn member_of_two(w: &mut MonitorWorld, first: String, second: String) {
    let w = &mut w.library;
    for title in [first, second] {
        let vc = w.fx().create_virtual_collection(&title, None);
        w.fx().run(LibraryCommand::AddToVirtualCollection {
            library_id: w.fx().library(),
            virtual_collection_id: vc.clone(),
            file_ids: w.files.clone(),
        });
        w.virtuals.insert(title, vc);
    }
}

#[when(expr = "the owner removes the file from {string}")]
fn remove_member(w: &mut MonitorWorld, title: String) {
    let w = &mut w.library;
    w.fx().run(LibraryCommand::RemoveFromVirtualCollection {
        library_id: w.fx().library(),
        virtual_collection_id: w.virtual_collection(&title),
        file_ids: w.files.clone(),
    });
}

#[then(expr = "the collection {string} should still list the file")]
fn collection_lists_file(w: &mut MonitorWorld, title: String) {
    let scope = FileScope::Collection {
        collection_id: w.library.collection(&title),
    };
    let listed = w.library.fx().list_files(scope, VisibilityFilter::Ordinary);
    assert_eq!(listed, w.library.files);
}

#[then(expr = "the virtual collection {string} should still list the file")]
fn virtual_lists_file(w: &mut MonitorWorld, title: String) {
    let scope = FileScope::VirtualCollection {
        virtual_collection_id: w.library.virtual_collection(&title),
    };
    let listed = w.library.fx().list_files(scope, VisibilityFilter::Ordinary);
    assert_eq!(listed, w.library.files);
}

#[then(expr = "the virtual collection {string} should list no file")]
fn virtual_lists_nothing(w: &mut MonitorWorld, title: String) {
    let scope = FileScope::VirtualCollection {
        virtual_collection_id: w.library.virtual_collection(&title),
    };
    assert!(w
        .library
        .fx()
        .list_files(scope, VisibilityFilter::Ordinary)
        .is_empty());
}

#[given(expr = "a rule-based virtual collection {string}")]
fn rule_based(w: &mut MonitorWorld, title: String) {
    let vc = w
        .library
        .fx()
        .create_virtual_collection(&title, Some("after:2026-01-01"));
    w.library.virtuals.insert(title, vc);
}

#[when(expr = "the owner adds the file to {string}")]
fn add_member(w: &mut MonitorWorld, title: String) {
    let w = &mut w.library;
    let result = w.fx().try_run(LibraryCommand::AddToVirtualCollection {
        library_id: w.fx().library(),
        virtual_collection_id: w.virtual_collection(&title),
        file_ids: w.files.clone(),
    });
    w.results.push(result);
}

#[then(expr = "the command should be refused as {string}")]
fn refused_as(w: &mut MonitorWorld, code: String) {
    let last = w.library.results.last().expect("a command ran");
    let err = last.as_ref().expect_err("refused");
    assert_eq!(
        serde_json::to_value(err.api_code()).expect("code"),
        serde_json::Value::String(code)
    );
}

#[when(expr = "the owner hides the first file and deletes the second")]
fn hide_and_delete(w: &mut MonitorWorld) {
    let w = &mut w.library;
    w.fx().run(LibraryCommand::HideFiles {
        library_id: w.fx().library(),
        file_ids: vec![w.files[0].clone()],
    });
    w.fx().run(LibraryCommand::DeleteFiles {
        library_id: w.fx().library(),
        file_ids: vec![w.files[1].clone()],
    });
}

#[then(expr = "the ordinary listing should show {int} file(s)")]
fn ordinary_shows(w: &mut MonitorWorld, count: usize) {
    assert_eq!(
        w.library
            .count(FileScope::Library, VisibilityFilter::Ordinary),
        count
    );
}

#[then(expr = "the hidden view should show {int} file(s)")]
fn hidden_shows(w: &mut MonitorWorld, count: usize) {
    assert_eq!(
        w.library
            .count(FileScope::Library, VisibilityFilter::Hidden),
        count
    );
}

#[then(expr = "the deleted view should show {int} file(s)")]
fn deleted_shows(w: &mut MonitorWorld, count: usize) {
    assert_eq!(
        w.library
            .count(FileScope::Library, VisibilityFilter::Deleted),
        count
    );
}

#[then(expr = "the deleted view should show {int} file to be purged {int} days after deletion")]
fn deleted_with_purge(w: &mut MonitorWorld, count: usize, days: i64) {
    let fx = w.library.fx();
    let request = fx.query(
        10,
        None,
        LibraryQuery::ListFiles {
            library_id: fx.library(),
            scope: FileScope::Library,
            visibility: VisibilityFilter::Deleted,
        },
    );
    let QueryAnswer::Files(page) = fx.service.query(request).expect("list") else {
        panic!("expected files");
    };
    assert_eq!(page.items.len(), count);
    for entry in &page.items {
        let deletion = entry.state.deletion.as_ref().expect("deletion");
        assert_eq!(
            deletion.purge_after_ms - deletion.deleted_at_ms,
            days * DAY_MS
        );
    }
}

#[given(expr = "the owner has deleted every file")]
fn deleted_every(w: &mut MonitorWorld) {
    let w = &mut w.library;
    w.fx().run(LibraryCommand::DeleteFiles {
        library_id: w.fx().library(),
        file_ids: w.files.clone(),
    });
}

#[when(expr = "the owner permanently deletes every file confirming {int} file")]
fn purge_confirming(w: &mut MonitorWorld, count: u32) {
    let w = &mut w.library;
    let result = w.fx().try_run(LibraryCommand::PurgeFiles {
        library_id: w.fx().library(),
        file_ids: w.files.clone(),
        confirmation: PurgeConfirmation {
            library_id: w.fx().library(),
            file_count: count,
        },
    });
    w.results.push(result);
}

#[when(expr = "the owner renames the collection {string} with a stale revision")]
fn rename_stale(w: &mut MonitorWorld, title: String) {
    let w = &mut w.library;
    w.commits_before = w.fx().catalog.commit_count();
    let command = LibraryCommand::RenameCollection {
        library_id: w.fx().library(),
        collection_id: w.collection(&title),
        title: "Renamed".into(),
    };
    let request = w.fx().request("1", command);
    let result = w.fx().service.execute("user:ana", request);
    w.results.push(result);
}

#[then(expr = "nothing should have been committed")]
fn nothing_committed(w: &mut MonitorWorld) {
    assert_eq!(
        w.library.fx().catalog.commit_count(),
        w.library.commits_before
    );
}

#[when(expr = "the owner sends the same create-collection command twice")]
fn same_command_twice(w: &mut MonitorWorld) {
    let w = &mut w.library;
    let request = filesquid_api::library::CommandRequest {
        envelope: CommandEnvelope::new(
            OperationId::new("op-retry").expect("op"),
            ExpectedRevision::new(w.fx().revision()).expect("revision"),
            OperationScope::new("library").expect("scope"),
        ),
        command: LibraryCommand::CreateCollection {
            library_id: w.fx().library(),
            title: "Again".into(),
            folder_id: None,
            sort: Default::default(),
        },
    };
    for _ in 0..2 {
        let result = w.fx().service.execute("user:ana", request.clone());
        w.results.push(result);
    }
}

#[then(expr = "both answers should name the same collection")]
fn same_collection(w: &mut MonitorWorld) {
    let ids: Vec<_> = w
        .library
        .results
        .iter()
        .map(|r| r.as_ref().expect("committed").created_id.clone())
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids[0].is_some());
    assert_eq!(ids[0], ids[1]);
}

#[then(expr = "the library should list {int} collections")]
fn lists_collections(w: &mut MonitorWorld, count: usize) {
    assert_eq!(w.library.fx().list_collections().len(), count);
}

#[when(expr = "the owner lists the library {int} files per page")]
fn list_paged(w: &mut MonitorWorld, per_page: u32) {
    let fx = w.library.fx();
    w.library.listed =
        fx.list_files_paged(FileScope::Library, VisibilityFilter::Ordinary, per_page);
}

#[then(expr = "every file should appear exactly once in identifier order")]
fn every_file_once(w: &mut MonitorWorld) {
    let mut expected = w.library.files.clone();
    expected.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    assert_eq!(w.library.listed, expected);
}

#[then(expr = "a query asking for {int} items per page should be refused")]
fn oversized_page(_w: &mut MonitorWorld, size: u32) {
    let json = serde_json::json!({
        "envelope": {"schema_version": 1, "page_size": size, "scope": "library"},
        "query": {"query": "deletion_policy"}
    });
    assert!(serde_json::from_value::<QueryRequest>(json).is_err());
}

#[when(expr = "the owner renames the collection {string} to {string}")]
fn rename_to(w: &mut MonitorWorld, title: String, new_title: String) {
    let w = &mut w.library;
    w.fx().run(LibraryCommand::RenameCollection {
        library_id: w.fx().library(),
        collection_id: w.collection(&title),
        title: new_title,
    });
}

#[then(expr = "the catalog should hold one journal entry per commit")]
fn one_entry_per_commit(w: &mut MonitorWorld) {
    let catalog = &w.library.fx().catalog;
    assert_eq!(
        catalog.journal_entries().len() as u64,
        catalog.operation_count()
    );
}

#[then(expr = "no journal entry should contain {string} or {string}")]
fn journal_redacted(w: &mut MonitorWorld, first: String, second: String) {
    let text = serde_json::to_string(&w.library.fx().catalog.journal_entries()).expect("json");
    assert!(!text.contains(&first), "{text}");
    assert!(!text.contains(&second), "{text}");
}

/// Send a rename of the collection `title` to `new_title` as operation `op` at the current
/// revision, remembering the request and the journal and revision before it.
fn rename_as_operation(w: &mut LibraryWorld, title: &str, new_title: String, op: String) {
    w.commits_before = w.fx().catalog.commit_count();
    w.journal_before = w.fx().catalog.journal_entries().len();
    w.revision_before = w.fx().revision();
    let request = CommandRequest {
        envelope: CommandEnvelope::new(
            OperationId::new(op.clone()).expect("op"),
            ExpectedRevision::new(w.revision_before.clone()).expect("revision"),
            OperationScope::new("library").expect("scope"),
        ),
        command: LibraryCommand::RenameCollection {
            library_id: w.fx().library(),
            collection_id: w.collection(title),
            title: new_title,
        },
    };
    let result = w.fx().service.execute("user:ana", request.clone());
    w.results.push(result);
    w.sent.insert(op, request);
}

#[when(expr = "the owner renames the collection {string} to {string} as operation {string}")]
fn rename_to_as(w: &mut MonitorWorld, title: String, new_title: String, op: String) {
    rename_as_operation(&mut w.library, &title, new_title, op);
}

#[given(expr = "the owner has renamed the collection {string} to {string} as operation {string}")]
fn renamed_to_as(w: &mut MonitorWorld, title: String, new_title: String, op: String) {
    rename_as_operation(&mut w.library, &title, new_title, op);
}

#[when(expr = "the owner retries operation {string}")]
fn retry_operation(w: &mut MonitorWorld, op: String) {
    let w = &mut w.library;
    let request = w
        .sent
        .get(&op)
        .cloned()
        .expect("a request sent under this operation");
    let result = w.fx().service.execute("user:ana", request);
    w.results.push(result);
}

#[then(expr = "the command should answer committed at the current revision")]
fn committed_at_current(w: &mut MonitorWorld) {
    let last = w.library.results.last().expect("a command ran");
    let result = last.as_ref().expect("committed");
    assert_eq!(result.outcome.kind(), CommandOutcomeKind::Committed);
    assert_eq!(
        result.revision.as_deref(),
        Some(w.library.revision_before.as_str())
    );
    assert_eq!(w.library.fx().revision(), w.library.revision_before);
}

#[then(expr = "the catalog should hold no receipt for operation {string}")]
fn no_receipt(w: &mut MonitorWorld, op: String) {
    let op = OperationId::new(op).expect("op");
    assert_eq!(w.library.fx().catalog.receipt(&op).expect("read"), None);
}

#[then(expr = "no journal entry should have been stored")]
fn no_journal_entry(w: &mut MonitorWorld) {
    let fx = w.library.fx();
    assert_eq!(fx.catalog.journal_entries().len(), w.library.journal_before);
    assert!(fx.failure_journal().is_empty());
}

// ---- Task API-F2.15: one Recently deleted, restore, retention and expiry ----

/// The entry of file number `n` of the scenario.
fn entry_of(w: &MonitorWorld, n: usize) -> filesquid_api::library::FileEntry {
    let id = &w.library.files[n];
    w.library
        .fx()
        .catalog
        .file(id)
        .expect("read")
        .expect("file")
}

#[when(expr = "the owner deletes the first file on its own")]
fn delete_first(w: &mut MonitorWorld) {
    let fx = w.library.fx();
    fx.run(LibraryCommand::DeleteFiles {
        library_id: fx.library(),
        file_ids: vec![w.library.files[0].clone()],
    });
}

#[when(expr = "the owner deletes the second file on its own")]
fn delete_second(w: &mut MonitorWorld) {
    let fx = w.library.fx();
    fx.run(LibraryCommand::DeleteFiles {
        library_id: fx.library(),
        file_ids: vec![w.library.files[1].clone()],
    });
}

#[then(expr = "the first file should be deleted one by one")]
fn first_one_by_one(w: &mut MonitorWorld) {
    let deletion = entry_of(w, 0).state.deletion.expect("deleted");
    assert_eq!(
        deletion.cause,
        filesquid_api::library::DeletionCause::OneByOne
    );
}

#[then(expr = "the second file should be deleted with its collection")]
fn second_with_collection(w: &mut MonitorWorld) {
    let deletion = entry_of(w, 1).state.deletion.expect("deleted");
    assert_eq!(
        deletion.cause,
        filesquid_api::library::DeletionCause::WithCollection
    );
}

#[then(expr = "every deleted file should remember the collection title {string}")]
fn remember_title(w: &mut MonitorWorld, title: String) {
    for n in 0..w.library.files.len() {
        assert_eq!(
            entry_of(w, n).removed_home_title.as_deref(),
            Some(title.as_str())
        );
    }
}

#[given(expr = "a collection titled {string} already exists")]
fn titled_collection(w: &mut MonitorWorld, title: String) {
    let id = w.library.fx().create_collection(&title);
    w.library.collections.insert(title, id);
}

#[given(expr = "the owner deletes the collection {string}")]
fn given_delete_collection(w: &mut MonitorWorld, title: String) {
    delete_collection(w, title);
}

#[given(expr = "every untitled collection title up to 9999 is taken")]
fn every_title_taken(w: &mut MonitorWorld) {
    let fx = w.library.fx();
    for n in 1..=filesquid_api::library::MAX_UNTITLED_TITLES {
        let title = match n {
            1 => filesquid_api::library::UNTITLED_COLLECTION_TITLE.to_string(),
            n => format!("{} {n}", filesquid_api::library::UNTITLED_COLLECTION_TITLE),
        };
        let id = CollectionId::new(format!("taken-{n}")).expect("id");
        let collection = filesquid_core::Collection::new(id, fx.library(), title).expect("c");
        fx.catalog.insert_collection(collection).expect("insert");
    }
}

#[when(expr = "the owner restores the file")]
fn restore_file(w: &mut MonitorWorld) {
    let fx = w.library.fx();
    let result = fx.try_run(LibraryCommand::RestoreFiles {
        library_id: fx.library(),
        file_ids: vec![w.library.files[0].clone()],
    });
    w.library.results.push(result);
}

#[then(expr = "the file should be restored into a new collection titled {string}")]
fn restored_into(w: &mut MonitorWorld, title: String) {
    let result = w
        .library
        .results
        .last()
        .expect("a result")
        .as_ref()
        .expect("restored");
    let made = &result.restored_into[0];
    assert_eq!(made.title, title);
    assert_eq!(
        entry_of(w, 0).file.home_collection_id(),
        &made.collection_id
    );
}

#[then(expr = "it should keep its place in its object")]
fn keeps_place(w: &mut MonitorWorld) {
    let entry = entry_of(w, 0);
    assert!(entry.state.deletion.is_none());
    assert_eq!(
        entry.file.id(),
        &w.library.files[0],
        "the same file and object"
    );
}

#[then(expr = "the file should still be deleted")]
fn still_deleted(w: &mut MonitorWorld) {
    assert!(entry_of(w, 0).state.deletion.is_some());
}

#[when(expr = "the owner sets the library's retention to {int} days")]
fn set_retention(w: &mut MonitorWorld, days: u32) {
    let fx = w.library.fx();
    let result = fx.try_run(LibraryCommand::SetLibraryRetention {
        library_id: fx.library(),
        retention_days: Some(days),
    });
    w.library.results.push(result);
}

#[then(expr = "the second file should be purged {int} days after deletion")]
fn second_purged_after(w: &mut MonitorWorld, days: i64) {
    let deletion = entry_of(w, 1).state.deletion.expect("deleted");
    assert_eq!(
        deletion.purge_after_ms - deletion.deleted_at_ms,
        days * DAY_MS
    );
}

/// Run the expiry `days` later under `expiry` and keep its report.
fn run_expiry(w: &mut MonitorWorld, days: i64, expiry: &str) {
    use filesquid_api::library::{
        ExpiryMode, InstallationSettings, MemorySettings, RetentionSettings,
    };
    let fx = w.library.fx();
    let mode = match expiry {
        "delete_all_version_history" => ExpiryMode::DeleteAllVersionHistory,
        _ => ExpiryMode::KeepVersionHistory,
    };
    let settings = std::sync::Arc::new(MemorySettings::new());
    let stored = InstallationSettings {
        expiry: mode,
        ..InstallationSettings::default()
    };
    let seed =
        filesquid_api::journal::JournalEntry::new("x", filesquid_api::journal::Outcome::Succeeded);
    settings.store(&stored, seed).expect("settings");
    let later = NOW_MS + days * DAY_MS;
    let service = fx
        .service
        .clone()
        .with_clock(std::sync::Arc::new(move || later))
        .with_settings(settings);
    service
        .expire_library("system", &fx.library(), fx.catalog.as_ref())
        .expect("expiry");
}

#[when(expr = "the expiry runs {int} days later under {string}")]
fn expiry_runs(w: &mut MonitorWorld, days: i64, expiry: String) {
    run_expiry(w, days, &expiry);
}

#[given(expr = "the next object purge fails")]
fn next_purge_fails(w: &mut MonitorWorld) {
    w.library.fx().catalog.fail_next_purges(1);
}

#[then(expr = "no file should be listed in the deleted view")]
fn none_deleted(w: &mut MonitorWorld) {
    assert_eq!(
        w.library
            .count(FileScope::Library, VisibilityFilter::Deleted),
        0
    );
}

/// The in-memory catalog's object purger records each object work it was handed; the
/// tombstone written to a real OCFL object (its state, retained history and no content) is
/// asserted over the desktop catalog by `filesquid-native`'s `assert_tombstone` tests.
#[then(expr = "each expired file's object should become a tombstone")]
fn objects_tombstoned(w: &mut MonitorWorld) {
    let catalog = &w.library.fx().catalog;
    let done = catalog.purged_objects();
    let mut ids: Vec<&str> = done.iter().map(|(id, _)| id.as_str()).collect();
    let mut expected: Vec<&str> = w.library.files.iter().map(FileId::as_str).collect();
    ids.sort();
    expected.sort();
    assert_eq!(ids, expected, "one object work per expired file");
    assert!(done
        .iter()
        .all(|(_, mode)| *mode == filesquid_api::library::ExpiryMode::KeepVersionHistory));
}

#[then(expr = "each expired file's object should be deleted")]
fn objects_deleted(w: &mut MonitorWorld) {
    let done = w.library.fx().catalog.purged_objects();
    assert_eq!(done.len(), w.library.files.len());
    assert!(done
        .iter()
        .all(|(_, mode)| *mode == filesquid_api::library::ExpiryMode::DeleteAllVersionHistory));
}

#[then(expr = "the purge should be journaled once with opaque IDs only")]
fn purge_journaled(w: &mut MonitorWorld) {
    let journal = w.library.fx().catalog.journal_entries();
    let purges: Vec<_> = journal
        .iter()
        .filter(|e| e.operation == filesquid_api::library::EXPIRY_OPERATION)
        .collect();
    assert_eq!(purges.len(), 1);
    let text = serde_json::to_string(purges[0]).expect("json");
    assert!(!text.contains("Trips"), "{text}");
}

#[then(expr = "the object purge should be journaled as failed")]
fn purge_failed(w: &mut MonitorWorld) {
    let failed = w.library.fx().failure_journal();
    assert!(failed.iter().any(|e| {
        e.operation == filesquid_api::library::EXPIRY_OBJECT_OPERATION
            && e.outcome == filesquid_api::journal::Outcome::Failed
    }));
}

#[then(expr = "the command should be refused as {string} with the code {string}")]
fn refused_with_code(w: &mut MonitorWorld, general: String, code: String) {
    refused_as(w, general);
    let last = w.library.results.last().expect("a command ran");
    assert_eq!(last.as_ref().expect_err("refused").error_code(), code);
}
