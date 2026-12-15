//! Router-level integration tests for Task API-F2.37 (API-S-039, API-S-019, API-S-035,
//! API-S-038): library commands and routes on the aggregate layout with the current-state
//! derived snapshot under `extensions/filesquid-snapshot/` and no OCFL object at `snapshot/`.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use filesquid_api::auth::{Authoriser, LaunchToken};
use filesquid_api::canonical::aggregate::{aggregate_object_id, aggregate_object_root};
use filesquid_api::canonical::derived::SNAPSHOT_MANIFEST_KEY;
use filesquid_api::canonical::hierarchy::MAX_DELETION_PREVIEW_AGGREGATES;
use filesquid_api::canonical::layout::SNAPSHOT_ROOT;
use filesquid_api::canonical::objects::discover_library_id;
use filesquid_api::canonical::upload::{new_upload_record, UploadInput};
use filesquid_api::canonical::{
    commit_file_original, file_object_id, file_object_root, OwnerReadable,
};
use filesquid_api::files::{FileLibrary, FileService};
use filesquid_api::history::{HostFacts, ProvenanceContext};
use filesquid_api::journal::MemoryJournal;
use filesquid_api::library::{
    CommandRequest, LibraryCatalog, LibraryCommand, LibraryService, ProfileCatalog,
};
use filesquid_api::monitor::{Monitor, MonitorConfig, StaticHostChecks};
use filesquid_api::operation::{CommandEnvelope, ExpectedRevision, OperationId, OperationScope};
use filesquid_api::{router, ApiState};
use filesquid_core::{CollectionId, FileId, InstallationId, LibraryId, RepositoryId};
use filesquid_ocfl::change::{ChangeModel, StagingArea, VersionMeta};
use filesquid_ocfl::read::Object;
use filesquid_ocfl::storage::{MemoryBackend, StorageBackend, StorageKey};
use filesquid_ocfl::write::{LeaseConfig, LeaseStore, SystemClock};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

type TestLeases = LeaseStore<MemoryBackend, SystemClock>;

struct Rig {
    state: ApiState,
    token: String,
    storage: Arc<MemoryBackend>,
    staging: Arc<MemoryBackend>,
    reservations: Arc<TestLeases>,
    catalog: Arc<ProfileCatalog<MemoryBackend, TestLeases, MemoryBackend>>,
    service: Arc<LibraryService>,
    files: Arc<FileService<MemoryBackend, TestLeases, MemoryBackend>>,
    monitor: Monitor,
    repo_id: RepositoryId,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.monitor.shutdown();
    }
}

impl Rig {
    fn start() -> Self {
        let storage = Arc::new(MemoryBackend::new());
        let staging = Arc::new(MemoryBackend::new());
        let reservations = Arc::new(
            LeaseStore::new(
                MemoryBackend::new(),
                "leases",
                SystemClock,
                LeaseConfig::default(),
            )
            .expect("leases"),
        );
        let store = Arc::new(MemoryJournal::new("desktop"));
        let state = ApiState::new();
        let monitor = Monitor::start(
            store,
            Arc::new(StaticHostChecks::healthy()),
            MonitorConfig::new("desktop"),
            state.events.clone(),
        );
        state.install_monitor(monitor.clone());
        let launch = LaunchToken::generate().expect("token");
        let token = launch.secret().to_string();
        state.install_authoriser(Authoriser::desktop_owner(&launch));

        let prov = ProvenanceContext {
            installation: InstallationId::parse("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa").unwrap(),
            host: HostFacts {
                product: "FileSquid".into(),
                distribution: "filesquid".into(),
                version: "0.1.0".into(),
            },
        };
        let catalog = Arc::new(
            ProfileCatalog::new(
                storage.clone(),
                reservations.clone(),
                staging.clone(),
                monitor.journal(),
            )
            .with_provenance(prov),
        );
        let service = Arc::new(LibraryService::new(catalog.clone(), monitor.journal()));
        state.install_library_service(service.clone());
        let files = Arc::new(FileService::new());
        state.install_files(files.clone());
        Self {
            state,
            token,
            storage,
            staging,
            reservations,
            catalog,
            service,
            files,
            monitor,
            repo_id: RepositoryId::new("00000000-0000-4000-8000-000000000001").unwrap(),
        }
    }

    fn create_library(&self, name: &str) -> String {
        let res = self
            .service
            .execute(
                "owner",
                CommandRequest {
                    envelope: CommandEnvelope::new(
                        OperationId::new("op-create-lib").unwrap(),
                        ExpectedRevision::new("0").unwrap(),
                        OperationScope::new("repository:root").unwrap(),
                    ),
                    command: LibraryCommand::CreateLibrary {
                        repository_id: self.repo_id.clone(),
                        name: name.into(),
                    },
                },
            )
            .expect("create library");
        let lib_id = res.created_id.expect("lib id");
        self.files.open_library(
            &LibraryId::new(&lib_id).unwrap(),
            FileLibrary {
                backend: self.storage.clone(),
                reservations: self.reservations.clone(),
                staging: self.staging.clone(),
                staging_prefix: format!("files/{lib_id}"),
            },
        );
        lib_id
    }

    async fn add_file(&self, lib_id: &str, parent_id: &str, name: &str, op_id: &str) -> String {
        let file_id = FileId::new(filesquid_api::library::mint_uuid_v4().unwrap()).unwrap();
        let bytes = b"sample-content";
        let input = UploadInput {
            name,
            name_normalization: filesquid_metadata::import::NameForm::Nfc,
            declared_size: bytes.len() as u64,
            last_modified: Some("2026-12-14T00:00:00Z"),
            media_type: "text/plain",
            operation_id: Some(op_id),
            started: "2026-12-14T00:00:00Z",
            finished: "2026-12-14T00:00:00Z",
            object_version: "v1",
        };
        let mut record = new_upload_record(&file_id, &input, bytes).expect("upload record");
        record
            .item_mut()
            .set_parent_id(Some(parent_id))
            .expect("parent");
        let root = file_object_root(&file_id).unwrap();
        let area =
            StagingArea::new(self.staging.as_ref(), &format!("up/{}", file_id.as_str())).unwrap();
        let model = ChangeModel::new(
            self.storage.as_ref(),
            self.reservations.as_ref(),
            "test",
            &root,
            file_object_id(&file_id),
            area,
        );
        let meta = VersionMeta::new("2026-12-14T00:00:00Z").with_message(op_id);
        let receipt =
            commit_file_original(&model, &OwnerReadable, &file_id, &record, None, bytes, meta)
                .await
                .expect("commit file")
                .expect("receipt");
        self.catalog
            .sync_file_object(
                &LibraryId::new(lib_id).unwrap(),
                file_id.as_str(),
                &record,
                &receipt.version.to_string(),
                "owner",
                op_id,
            )
            .expect("sync file");
        file_id.as_str().to_string()
    }

    async fn send(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token));
        let req = match body {
            Some(json_body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json_body.to_string()))
                .expect("request"),
            None => builder.body(Body::empty()).expect("request"),
        };
        let resp = router(self.state.clone())
            .oneshot(req)
            .await
            .expect("response");
        let status = resp.status();
        let bytes = resp.into_body().collect().await.expect("body").to_bytes();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }
}

#[tokio::test]
async fn create_collection_writes_aggregate_and_derived_snapshot_with_no_snapshot_object() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");

    // No OCFL object at snapshot/
    let snap_decl = StorageKey::new(&format!("{SNAPSHOT_ROOT}/0=ocfl_object_1.1")).unwrap();
    assert!(!rig.storage.exists(&snap_decl).await.unwrap());
    // Derived snapshot manifest exists
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    assert!(rig.storage.exists(&manifest_key).await.unwrap());

    // Create collection via router expecting revision "0" (new object)
    let (status, body) = rig
        .send(
            Method::POST,
            "/api/v1/libraries/collections",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-col-1",
                    "expected_revision": "0",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "library_id": lib_id,
                    "title": "Photos"
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["kind"], "committed", "{body}");
    let col_id = body["result"]["collection_id"].as_str().expect("col id");
    let col_root = aggregate_object_root(col_id).unwrap();
    let col_decl = StorageKey::new(&format!("{col_root}/0=ocfl_object_1.1")).unwrap();
    assert!(rig.storage.exists(&col_decl).await.unwrap());
    assert!(!rig.storage.exists(&snap_decl).await.unwrap());

    // PROV-O record written on the collection aggregate version
    let col_obj = Object::open(rig.storage.as_ref(), &col_root).await.unwrap();
    let col_state = col_obj.state(col_obj.head()).unwrap();
    assert!(
        col_state.get("provenance/v1.jsonld").is_some(),
        "expected provenance/v1.jsonld on collection aggregate"
    );

    // Stale expected revision is refused as 409 conflict with no change
    let (status, conflict) = rig
        .send(
            Method::POST,
            "/api/v1/libraries/collections",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-col-stale",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "library_id": lib_id,
                    "title": "Stale"
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");
    assert_eq!(conflict["kind"], "conflict", "{conflict}");

    // discover_library_id finds the library aggregate
    let discovered = discover_library_id(rig.storage.as_ref()).await.unwrap();
    assert_eq!(discovered.as_deref(), Some(lib_id.as_str()));
    assert_eq!(MAX_DELETION_PREVIEW_AGGREGATES, 1_000);
}

#[tokio::test]
async fn namespace_registration_lives_in_library_aggregate_and_checks_expected_revision() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");

    // Stale expected revision ("v9") is refused as 409 conflict with no change
    let (status, conflict) = rig
        .send(
            Method::POST,
            "/api/v1/files/metadata/registrations",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-ns-stale",
                    "expected_revision": "v9",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "library_id": lib_id,
                    "prefix": "rico",
                    "iri": "https://www.ica.org/standards/RiC/ontology#",
                    "kind": "extension",
                    "terms": ["RecordSet"]
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");

    // Correct expected revision ("v1" = library aggregate head) commits v2 of library aggregate
    let (status, body) = rig
        .send(
            Method::POST,
            "/api/v1/files/metadata/registrations",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-ns-1",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "library_id": lib_id,
                    "prefix": "rico",
                    "iri": "https://www.ica.org/standards/RiC/ontology#",
                    "kind": "extension",
                    "terms": ["RecordSet"]
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["kind"], "committed", "{body}");
    assert_eq!(body["result"]["object_id"], aggregate_object_id(&lib_id));
    assert_eq!(body["result"]["version"], "v2");

    // Verify metadata/namespaces.md lives in aggregates/<library-id>, not snapshot/
    let lib_root = aggregate_object_root(&lib_id).unwrap();
    let obj = Object::open(rig.storage.as_ref(), &lib_root).await.unwrap();
    assert!(obj
        .state(obj.head())
        .unwrap()
        .get("metadata/namespaces.md")
        .is_some());
    let snap_decl = StorageKey::new(&format!("{SNAPSHOT_ROOT}/0=ocfl_object_1.1")).unwrap();
    assert!(!rig.storage.exists(&snap_decl).await.unwrap());

    // Delete derived snapshot and rebuild catalog: namespace survives!
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    let _ = rig.storage.delete(&manifest_key).await;
    rig.catalog
        .rebuild_from_storage(
            &LibraryId::new(&lib_id).unwrap(),
            rig.repo_id.clone(),
            "owner",
            "op-rebuild-ns",
        )
        .expect("rebuild");
    let (status, ns_view) = rig
        .send(
            Method::GET,
            &format!("/api/v1/files/metadata/namespaces?library_id={lib_id}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ns_view}");
    let list = ns_view["namespaces"].as_array().expect("namespaces");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["prefix"], "rico");
}

#[tokio::test]
async fn deletion_preview_confirmed_delete_restore_untitled_and_aggregate_purge() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");
    let lib = LibraryId::new(&lib_id).unwrap();

    // Create collection, folder, file, and a virtual collection listing that file
    let col_id = rig
        .service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-col").unwrap(),
                    ExpectedRevision::new("0").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::CreateCollection {
                    library_id: lib.clone(),
                    title: "Trips".into(),
                    folder_id: None,
                    sort: Default::default(),
                },
            },
        )
        .unwrap()
        .created_id
        .unwrap();
    let folder_id = rig
        .catalog
        .create_folder(&lib, &col_id, "Day 1", "owner", "op-folder")
        .unwrap();
    let file_id = rig
        .add_file(&lib_id, &folder_id, "beach.jpg", "op-file")
        .await;
    let vc_id = rig
        .service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-vc").unwrap(),
                    ExpectedRevision::new("0").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::CreateVirtualCollection {
                    library_id: lib.clone(),
                    title: "Favorites".into(),
                    expression: None,
                },
            },
        )
        .unwrap()
        .created_id
        .unwrap();
    rig.service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-vc-add").unwrap(),
                    ExpectedRevision::new("v1").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::AddToVirtualCollection {
                    library_id: lib.clone(),
                    virtual_collection_id: filesquid_core::VirtualCollectionId::new(&vc_id)
                        .unwrap(),
                    file_ids: vec![FileId::new(&file_id).unwrap()],
                },
            },
        )
        .unwrap();

    // Read-only deletion preview for the library aggregate itself is refused as 404 not_found
    let (status, lib_preview) = rig
        .send(
            Method::GET,
            &format!("/api/v1/recently-deleted/deletion-preview?library_id={lib_id}&aggregate_id={lib_id}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{lib_preview}");

    // delete_aggregate targeting a virtual collection is refused as invalid_aggregate
    let (status, vc_del) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-del-vc-wrong-cmd",
                    "expected_revision": "v2",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "delete_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": vc_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{vc_del}");

    // ReorderItem with an invalid order_key is refused as invalid_order_key
    let bad_reorder = rig.service.execute(
        "owner",
        CommandRequest {
            envelope: CommandEnvelope::new(
                OperationId::new("op-bad-reorder").unwrap(),
                ExpectedRevision::new("v1").unwrap(),
                OperationScope::new(format!("library:{lib_id}")).unwrap(),
            ),
            command: LibraryCommand::ReorderItem {
                library_id: lib.clone(),
                item_id: col_id.clone(),
                order_key: Some("bad\nkey".into()),
            },
        },
    );
    assert!(matches!(
        bad_reorder,
        Err(filesquid_api::library::LibraryError::Invalid {
            code: "invalid_order_key",
            ..
        })
    ));

    // Read-only deletion preview counts files & aggregates and lists the virtual collection
    let (status, preview) = rig
        .send(
            Method::GET,
            &format!("/api/v1/recently-deleted/deletion-preview?library_id={lib_id}&aggregate_id={col_id}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["file_count"], 1);
    assert_eq!(preview["aggregate_count"], 1);
    assert_eq!(preview["other_aggregates_total"], 1);
    assert_eq!(preview["other_aggregates"][0]["aggregate_id"], vc_id);
    assert_eq!(preview["other_aggregates"][0]["title"], "Favorites");

    // Delete without confirmation is refused as confirmation_required
    let (status, refused) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-del-unconfirmed",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "delete_collection",
                    "library_id": lib_id,
                    "collection_id": col_id,
                    "confirmed": false
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(refused["sub_code"], "confirmation_required", "{refused}");

    // Confirmed delete writes 1 version of collection aggregate (v2) and file reads as deleted
    let (status, deleted) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-del-confirmed",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "delete_collection",
                    "library_id": lib_id,
                    "collection_id": col_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{deleted}");
    assert_eq!(
        rig.catalog
            .object_revision(&lib, &col_id)
            .unwrap()
            .as_deref(),
        Some("v2")
    );
    assert_eq!(
        rig.catalog
            .object_revision(&lib, &file_id)
            .unwrap()
            .as_deref(),
        Some("v1"),
        "deleting a collection must write no version of its descendant files"
    );
    let file_entry = rig
        .catalog
        .file(&FileId::new(&file_id).unwrap())
        .unwrap()
        .unwrap();
    assert!(file_entry.state.deletion.is_some());

    // Permanent deletion of deleted collection with live children is refused as aggregate_not_empty
    let (status, not_empty) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-purge-nonempty",
                    "expected_revision": "v2",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "purge_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": col_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{not_empty}");
    assert_eq!(not_empty["sub_code"], "aggregate_not_empty", "{not_empty}");

    // Restoring the file while its collection is deleted creates one "untitled collection" aggregate
    let (status, restored) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-restore-file",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "restore_files",
                    "library_id": lib_id,
                    "file_ids": [file_id]
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    let restored_into = restored["result"]["restored_into"]
        .as_array()
        .expect("restored_into");
    assert_eq!(restored_into.len(), 1);
    assert_eq!(restored_into[0]["title"], "untitled collection");
    let untitled_id = restored_into[0]["collection_id"].as_str().unwrap();
    assert!(rig
        .catalog
        .collection(&CollectionId::new(untitled_id).unwrap())
        .unwrap()
        .is_some());

    // Expiry never expires an aggregate, even an empty deleted one!
    let report = rig
        .service
        .expire_library("system", &lib, rig.catalog.as_ref())
        .expect("expiry");
    assert_eq!(report.expired, 0);
    assert!(rig
        .catalog
        .object_revision(&lib, &folder_id)
        .unwrap()
        .is_some());

    // Permanently delete the now-empty deleted folder (at v1) then the now-empty deleted collection (at v2)
    let (status, p1) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-purge-folder",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "purge_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": folder_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p1}");
    let (status, p2) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-purge-col",
                    "expected_revision": "v2",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "purge_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": col_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{p2}");
    assert!(rig
        .catalog
        .object_revision(&lib, &col_id)
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn retention_period_in_library_aggregate_survives_loss_of_snapshot_and_catalog() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");
    let lib = LibraryId::new(&lib_id).unwrap();

    let (status, body) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-ret-set",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "set_library_retention",
                    "library_id": lib_id,
                    "retention_days": 90
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Delete derived snapshot and rebuild from objects alone
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    let _ = rig.storage.delete(&manifest_key).await;
    let rebuilt = rig
        .catalog
        .rebuild_from_storage(&lib, rig.repo_id.clone(), "owner", "op-rebuild-ret")
        .expect("rebuild");
    assert!(rebuilt.disagreed);
    let state = rig.catalog.library(&lib).unwrap().unwrap();
    assert_eq!(state.retention_days, Some(90));
    assert_eq!(state.revision, "v2");
}

#[tokio::test]
async fn folder_delete_restores_into_nearest_live_collection_and_expiry_skips_aggregates() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");
    let lib = LibraryId::new(&lib_id).unwrap();

    let col_id = rig
        .service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-col-near").unwrap(),
                    ExpectedRevision::new("0").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::CreateCollection {
                    library_id: lib.clone(),
                    title: "Work".into(),
                    folder_id: None,
                    sort: Default::default(),
                },
            },
        )
        .unwrap()
        .created_id
        .unwrap();
    let folder_id = rig
        .catalog
        .create_folder(&lib, &col_id, "Drafts", "owner", "op-folder-near")
        .unwrap();
    let file_id = rig
        .add_file(&lib_id, &folder_id, "notes.txt", "op-file-near")
        .await;

    // Delete folder without confirmation is refused as confirmation_required
    let (status, unconfirmed_del) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-del-folder-unconfirmed",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "delete_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": folder_id,
                    "confirmed": false
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{unconfirmed_del}");
    assert_eq!(
        unconfirmed_del["sub_code"], "confirmation_required",
        "{unconfirmed_del}"
    );

    // Delete the folder (collection remains live)
    let (status, deleted) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-del-folder-near",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "delete_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": folder_id,
                    "confirmed": true
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{deleted}");

    // Purge folder without confirmation is refused as confirmation_required
    let (status, unconfirmed_purge) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-purge-folder-unconfirmed",
                    "expected_revision": "v2",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "purge_aggregate",
                    "library_id": lib_id,
                    "aggregate_id": folder_id,
                    "confirmed": false
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{unconfirmed_purge}");
    assert_eq!(
        unconfirmed_purge["sub_code"], "confirmation_required",
        "{unconfirmed_purge}"
    );
    assert_eq!(
        rig.catalog
            .object_revision(&lib, &folder_id)
            .unwrap()
            .as_deref(),
        Some("v2")
    );
    assert!(rig
        .catalog
        .file(&FileId::new(&file_id).unwrap())
        .unwrap()
        .unwrap()
        .state
        .deletion
        .is_some());

    // Restore the file: it must land in the live parent collection "Work", not "untitled collection"
    let (status, restored) = rig
        .send(
            Method::POST,
            "/api/v1/recently-deleted/commands",
            Some(json!({
                "envelope": {
                    "schema_version": 1,
                    "operation_id": "op-restore-near",
                    "expected_revision": "v1",
                    "scope": format!("library:{lib_id}")
                },
                "input": {
                    "command": "restore_files",
                    "library_id": lib_id,
                    "file_ids": [file_id]
                }
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert!(
        restored["result"]
            .get("restored_into")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty),
        "{restored}"
    );
    let restored_file = rig
        .catalog
        .file(&FileId::new(&file_id).unwrap())
        .unwrap()
        .unwrap();
    assert!(restored_file.state.deletion.is_none());
    assert_eq!(restored_file.file.home_collection_id().as_str(), col_id);

    // Expiry never expires the empty deleted folder aggregate
    let report = rig
        .service
        .expire_library("system", &lib, rig.catalog.as_ref())
        .expect("expiry");
    assert_eq!(report.expired, 0);
    assert!(rig
        .catalog
        .object_revision(&lib, &folder_id)
        .unwrap()
        .is_some());
}

#[test]
fn deletion_preview_caps_other_aggregates_at_one_thousand_and_reports_total() {
    use filesquid_api::canonical::hierarchy::{Entry, EntryKind, LibraryIndex};
    use filesquid_metadata::aggregate::{TYPE_COLLECTION, TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION};

    let make =
        |id: &str, kind: EntryKind, name: &str, parent_id: Option<&str>, members: Vec<String>| {
            Entry {
                id: id.into(),
                kind,
                name: name.into(),
                parent_id: parent_id.map(str::to_string),
                hidden: false,
                deleted: None,
                order: None,
                members,
                creation: None,
                retention_days: None,
                version: "v1".into(),
            }
        };
    let mut idx = LibraryIndex::new("lib-1");
    idx.apply(make(
        "lib-1",
        EntryKind::Aggregate(TYPE_LIBRARY.into()),
        "Lib",
        None,
        vec![],
    ));
    idx.apply(make(
        "col-1",
        EntryKind::Aggregate(TYPE_COLLECTION.into()),
        "Col",
        None,
        vec![],
    ));
    idx.apply(make(
        "file-1",
        EntryKind::File,
        "f.jpg",
        Some("col-1"),
        vec![],
    ));
    for i in 0..1_005 {
        idx.apply(make(
            &format!("vc-{i:04}"),
            EntryKind::Aggregate(TYPE_VIRTUAL_COLLECTION.into()),
            &format!("VC {i}"),
            None,
            vec!["file-1".into()],
        ));
    }

    let preview = idx.deletion_preview("col-1").expect("preview");
    assert_eq!(preview.file_count, 1);
    assert_eq!(preview.aggregate_count, 0);
    assert_eq!(
        preview.other_aggregates.len(),
        MAX_DELETION_PREVIEW_AGGREGATES
    );
    assert_eq!(preview.other_aggregates_total, 1_005);
}

#[tokio::test]
async fn noop_collection_rename_writes_no_version_and_no_provo_record() {
    let rig = Rig::start();
    let lib_id = rig.create_library("Archive");
    let lib = LibraryId::new(&lib_id).unwrap();

    let col_id = rig
        .service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-col-noop").unwrap(),
                    ExpectedRevision::new("0").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::CreateCollection {
                    library_id: lib.clone(),
                    title: "Photos".into(),
                    folder_id: None,
                    sort: Default::default(),
                },
            },
        )
        .unwrap()
        .created_id
        .unwrap();

    let receipt = rig
        .service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-col-rename-noop").unwrap(),
                    ExpectedRevision::new("v1").unwrap(),
                    OperationScope::new(format!("library:{lib_id}")).unwrap(),
                ),
                command: LibraryCommand::RenameCollection {
                    library_id: lib.clone(),
                    collection_id: CollectionId::new(&col_id).unwrap(),
                    title: "Photos".into(),
                },
            },
        )
        .unwrap();
    assert_eq!(receipt.revision.as_deref(), Some("v1"));
    let col_root = aggregate_object_root(&col_id).unwrap();
    let col_obj = Object::open(rig.storage.as_ref(), &col_root).await.unwrap();
    assert_eq!(col_obj.head().to_string(), "v1");
    assert!(col_obj
        .state(col_obj.head())
        .unwrap()
        .get("provenance/v2.jsonld")
        .is_none());
}
