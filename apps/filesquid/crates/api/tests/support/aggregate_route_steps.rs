//! Step definitions for `aggregate_library_commands_and_routes_API-S-039.feature` (Task
//! API-F2.37; API-S-039, API-S-019, API-S-035, API-S-038).

use crate::MonitorWorld;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use cucumber::{given, then, when};
use filesquid_api::auth::{Authoriser, LaunchToken};
use filesquid_api::canonical::aggregate::aggregate_object_root;
use filesquid_api::canonical::derived::SNAPSHOT_MANIFEST_KEY;
use filesquid_api::canonical::layout::SNAPSHOT_ROOT;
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
use filesquid_core::{FileId, InstallationId, LibraryId, RepositoryId, VirtualCollectionId};
use filesquid_ocfl::change::{ChangeModel, StagingArea, VersionMeta};
use filesquid_ocfl::read::Object;
use filesquid_ocfl::storage::{MemoryBackend, StorageBackend, StorageKey};
use filesquid_ocfl::write::{LeaseConfig, LeaseStore, SystemClock};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

type TestLeases = LeaseStore<MemoryBackend, SystemClock>;

/// Router-level fixture for aggregate-layout command scenarios.
pub(crate) struct AggregateRouteRig {
    state: ApiState,
    token: String,
    storage: Arc<MemoryBackend>,
    staging: Arc<MemoryBackend>,
    reservations: Arc<TestLeases>,
    catalog: Arc<ProfileCatalog<MemoryBackend, TestLeases, MemoryBackend>>,
    service: Arc<LibraryService>,
    monitor: Monitor,
    repo_id: RepositoryId,
    lib_id: String,
    ids: HashMap<String, String>,
    last_status: u16,
    last_body: Value,
    seq: u32,
}

impl Drop for AggregateRouteRig {
    fn drop(&mut self) {
        self.monitor.shutdown();
    }
}

impl AggregateRouteRig {
    fn start(name: &str) -> Self {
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
        let repo_id = RepositoryId::new("00000000-0000-4000-8000-000000000001").unwrap();
        let res = service
            .execute(
                "owner",
                CommandRequest {
                    envelope: CommandEnvelope::new(
                        OperationId::new("op-bdd-create-lib").unwrap(),
                        ExpectedRevision::new("0").unwrap(),
                        OperationScope::new("repository:root").unwrap(),
                    ),
                    command: LibraryCommand::CreateLibrary {
                        repository_id: repo_id.clone(),
                        name: name.into(),
                    },
                },
            )
            .expect("create lib");
        let lib_id = res.created_id.expect("lib id");
        files.open_library(
            &LibraryId::new(&lib_id).unwrap(),
            FileLibrary {
                backend: storage.clone(),
                reservations: reservations.clone(),
                staging: staging.clone(),
                staging_prefix: format!("files/{lib_id}"),
            },
        );
        Self {
            state,
            token,
            storage,
            staging,
            reservations,
            catalog,
            service,
            monitor,
            repo_id,
            lib_id,
            ids: HashMap::new(),
            last_status: 0,
            last_body: Value::Null,
            seq: 0,
        }
    }

    fn next_op(&mut self, prefix: &str) -> String {
        self.seq += 1;
        format!("{prefix}-{}", self.seq)
    }

    fn lib(&self) -> LibraryId {
        LibraryId::new(&self.lib_id).unwrap()
    }

    async fn send(&mut self, method: Method, uri: &str, body: Option<Value>) {
        let builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token));
        let req = match body {
            Some(json_body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json_body.to_string()))
                .expect("req"),
            None => builder.body(Body::empty()).expect("req"),
        };
        let resp = router(self.state.clone()).oneshot(req).await.expect("resp");
        self.last_status = resp.status().as_u16();
        let bytes = resp.into_body().collect().await.expect("body").to_bytes();
        self.last_body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    }

    fn seed_collection_and_folder(
        &mut self,
        col_title: &str,
        folder_title: &str,
    ) -> (String, String) {
        let op = self.next_op("op-seed-col");
        let col_id = self
            .service
            .execute(
                "owner",
                CommandRequest {
                    envelope: CommandEnvelope::new(
                        OperationId::new(&op).unwrap(),
                        ExpectedRevision::new("0").unwrap(),
                        OperationScope::new(format!("library:{}", self.lib_id)).unwrap(),
                    ),
                    command: LibraryCommand::CreateCollection {
                        library_id: self.lib(),
                        title: col_title.into(),
                        folder_id: None,
                        sort: Default::default(),
                    },
                },
            )
            .unwrap()
            .created_id
            .unwrap();
        let fop = self.next_op("op-seed-folder");
        let folder_id = self
            .catalog
            .create_folder(&self.lib(), &col_id, folder_title, "owner", &fop)
            .unwrap();
        self.ids.insert(col_title.into(), col_id.clone());
        self.ids.insert(folder_title.into(), folder_id.clone());
        (col_id, folder_id)
    }

    async fn seed_file_and_vc(&mut self, folder_id: &str, file_name: &str, vc_title: &str) {
        let file_id = FileId::new(filesquid_api::library::mint_uuid_v4().unwrap()).unwrap();
        let op = self.next_op("op-seed-file");
        let bytes = b"bdd-content";
        let input = UploadInput {
            name: file_name,
            name_normalization: filesquid_metadata::import::NameForm::Nfc,
            declared_size: bytes.len() as u64,
            last_modified: Some("2026-12-14T00:00:00Z"),
            media_type: "text/plain",
            operation_id: Some(&op),
            started: "2026-12-14T00:00:00Z",
            finished: "2026-12-14T00:00:00Z",
            object_version: "v1",
        };
        let mut record = new_upload_record(&file_id, &input, bytes).unwrap();
        record.item_mut().set_parent_id(Some(folder_id)).unwrap();
        let root = file_object_root(&file_id).unwrap();
        let area =
            StagingArea::new(self.staging.as_ref(), &format!("bdd/{}", file_id.as_str())).unwrap();
        let model = ChangeModel::new(
            self.storage.as_ref(),
            self.reservations.as_ref(),
            "bdd",
            &root,
            file_object_id(&file_id),
            area,
        );
        let meta = VersionMeta::new("2026-12-14T00:00:00Z").with_message(&op);
        let receipt =
            commit_file_original(&model, &OwnerReadable, &file_id, &record, None, bytes, meta)
                .await
                .unwrap()
                .unwrap();
        self.catalog
            .sync_file_object(
                &self.lib(),
                file_id.as_str(),
                &record,
                &receipt.version.to_string(),
                "owner",
                &op,
            )
            .unwrap();
        self.ids.insert(file_name.into(), file_id.as_str().into());
        let vop = self.next_op("op-seed-vc");
        let vc_id = self
            .service
            .execute(
                "owner",
                CommandRequest {
                    envelope: CommandEnvelope::new(
                        OperationId::new(&vop).unwrap(),
                        ExpectedRevision::new("0").unwrap(),
                        OperationScope::new(format!("library:{}", self.lib_id)).unwrap(),
                    ),
                    command: LibraryCommand::CreateVirtualCollection {
                        library_id: self.lib(),
                        title: vc_title.into(),
                        expression: None,
                    },
                },
            )
            .unwrap()
            .created_id
            .unwrap();
        let aop = self.next_op("op-seed-vc-add");
        self.service
            .execute(
                "owner",
                CommandRequest {
                    envelope: CommandEnvelope::new(
                        OperationId::new(&aop).unwrap(),
                        ExpectedRevision::new("v1").unwrap(),
                        OperationScope::new(format!("library:{}", self.lib_id)).unwrap(),
                    ),
                    command: LibraryCommand::AddToVirtualCollection {
                        library_id: self.lib(),
                        virtual_collection_id: VirtualCollectionId::new(&vc_id).unwrap(),
                        file_ids: vec![file_id],
                    },
                },
            )
            .unwrap();
        self.ids.insert(vc_title.into(), vc_id);
    }
}

fn rig(w: &mut MonitorWorld) -> &mut AggregateRouteRig {
    w.aggregate_route.as_mut().expect("aggregate_route rig")
}

#[given(expr = "an aggregate-route library {string} is open")]
fn open_lib(w: &mut MonitorWorld, name: String) {
    w.aggregate_route = Some(AggregateRouteRig::start(&name));
}

#[given(
    expr = "an aggregate-route library {string} has a collection {string} and a folder {string}"
)]
fn lib_with_col_and_folder(w: &mut MonitorWorld, name: String, col: String, folder: String) {
    let mut r = AggregateRouteRig::start(&name);
    r.seed_collection_and_folder(&col, &folder);
    w.aggregate_route = Some(r);
}

#[given(
    expr = "an aggregate-route library {string} has a collection {string}, a folder {string}, a file {string} and a virtual collection {string} listing that file"
)]
async fn lib_with_full_tree(
    w: &mut MonitorWorld,
    name: String,
    col: String,
    folder: String,
    file: String,
    vc: String,
) {
    let mut r = AggregateRouteRig::start(&name);
    let (_, folder_id) = r.seed_collection_and_folder(&col, &folder);
    r.seed_file_and_vc(&folder_id, &file, &vc).await;
    w.aggregate_route = Some(r);
}

#[when(expr = "the owner creates a collection {string} via the router expecting revision {string}")]
async fn create_col(w: &mut MonitorWorld, title: String, rev: String) {
    let r = rig(w);
    let op = r.next_op("op-create-col");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/libraries/collections",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": { "library_id": lib_id, "title": title }
        })),
    )
    .await;
}

#[when(expr = "the owner registers namespace {string} via the router expecting revision {string}")]
async fn register_ns(w: &mut MonitorWorld, prefix: String, rev: String) {
    let r = rig(w);
    let op = r.next_op("op-reg-ns");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/files/metadata/registrations",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": {
                "library_id": lib_id,
                "prefix": prefix,
                "iri": "https://www.ica.org/standards/RiC/ontology#",
                "kind": "extension",
                "terms": ["RecordSet"]
            }
        })),
    )
    .await;
}

#[when(expr = "the owner requests the deletion preview for collection {string}")]
async fn req_preview(w: &mut MonitorWorld, col: String) {
    let r = rig(w);
    let col_id = r.ids.get(&col).cloned().expect("col id");
    let uri = format!(
        "/api/v1/recently-deleted/deletion-preview?library_id={}&aggregate_id={col_id}",
        r.lib_id
    );
    r.send(Method::GET, &uri, None).await;
}

#[when(
    expr = "the owner deletes collection {string} via the router with confirmation {word} expecting revision {string}"
)]
async fn del_col(w: &mut MonitorWorld, col: String, confirmed: String, rev: String) {
    let r = rig(w);
    let col_id = r.ids.get(&col).cloned().expect("col id");
    let op = r.next_op("op-del-col");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/recently-deleted/commands",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": {
                "command": "delete_collection",
                "library_id": lib_id,
                "collection_id": col_id,
                "confirmed": confirmed == "true"
            }
        })),
    )
    .await;
}

#[when(
    expr = "the owner deletes folder {string} via the router with confirmation {word} expecting revision {string}"
)]
async fn del_folder(w: &mut MonitorWorld, folder: String, confirmed: String, rev: String) {
    let r = rig(w);
    let fid = r.ids.get(&folder).cloned().expect("folder id");
    let op = r.next_op("op-del-folder");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/recently-deleted/commands",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": {
                "command": "delete_aggregate",
                "library_id": lib_id,
                "aggregate_id": fid,
                "confirmed": confirmed == "true"
            }
        })),
    )
    .await;
}

#[when(
    expr = "the owner permanently deletes {word} {string} via the router with confirmation {word} expecting revision {string}"
)]
async fn purge_agg(
    w: &mut MonitorWorld,
    _kind: String,
    name: String,
    confirmed: String,
    rev: String,
) {
    let r = rig(w);
    let aid = r.ids.get(&name).cloned().expect("agg id");
    let op = r.next_op("op-purge-agg");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/recently-deleted/commands",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": {
                "command": "purge_aggregate",
                "library_id": lib_id,
                "aggregate_id": aid,
                "confirmed": confirmed == "true"
            }
        })),
    )
    .await;
}

#[when(expr = "the owner restores the file {string} via the router expecting revision {string}")]
async fn restore_file(w: &mut MonitorWorld, file: String, rev: String) {
    let r = rig(w);
    let fid = r.ids.get(&file).cloned().expect("file id");
    let op = r.next_op("op-restore-file");
    let lib_id = r.lib_id.clone();
    r.send(
        Method::POST,
        "/api/v1/recently-deleted/commands",
        Some(json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": rev,
                "scope": format!("library:{lib_id}")
            },
            "input": {
                "command": "restore_files",
                "library_id": lib_id,
                "file_ids": [fid]
            }
        })),
    )
    .await;
}

#[when("expiry runs on the aggregate-route library")]
fn run_expiry(w: &mut MonitorWorld) {
    let r = rig(w);
    let _ = r
        .service
        .expire_library("system", &r.lib(), r.catalog.as_ref())
        .expect("expiry");
}

#[then(expr = "the aggregate-route response should succeed with status {int}")]
fn check_ok(w: &mut MonitorWorld, status: u16) {
    let r = rig(w);
    assert_eq!(r.last_status, status, "{}", r.last_body);
}

#[then(expr = "the aggregate-route response should fail with status {int} and sub_code {string}")]
fn check_sub_code(w: &mut MonitorWorld, status: u16, sub_code: String) {
    let r = rig(w);
    assert_eq!(r.last_status, status, "{}", r.last_body);
    assert_eq!(r.last_body["sub_code"], sub_code, "{}", r.last_body);
}

#[then(expr = "the aggregate-route response should fail with status {int} and code {string}")]
fn check_code(w: &mut MonitorWorld, status: u16, code: String) {
    let r = rig(w);
    assert_eq!(r.last_status, status, "{}", r.last_body);
    assert_eq!(r.last_body["code"], code, "{}", r.last_body);
}

#[then("the created collection should exist as an aggregate object with a PROV-O record")]
async fn check_col_provo(w: &mut MonitorWorld) {
    let r = rig(w);
    let col_id = r.last_body["result"]["collection_id"]
        .as_str()
        .expect("col id");
    let root = aggregate_object_root(col_id).unwrap();
    let obj = Object::open(r.storage.as_ref(), &root).await.unwrap();
    assert!(obj
        .state(obj.head())
        .unwrap()
        .get("provenance/v1.jsonld")
        .is_some());
}

#[then("no OCFL snapshot object should exist in the aggregate-route library")]
async fn check_no_snapshot(w: &mut MonitorWorld) {
    let r = rig(w);
    let key = StorageKey::new(&format!("{SNAPSHOT_ROOT}/0=ocfl_object_1.1")).unwrap();
    assert!(!r.storage.exists(&key).await.unwrap());
}

#[then(expr = "the library aggregate should hold {string} at version {string}")]
async fn check_lib_file(w: &mut MonitorWorld, path: String, version: String) {
    let r = rig(w);
    let root = aggregate_object_root(&r.lib_id).unwrap();
    let obj = Object::open(r.storage.as_ref(), &root).await.unwrap();
    assert_eq!(obj.head().to_string(), version);
    assert!(obj.state(obj.head()).unwrap().get(&path).is_some());
}

#[then(expr = "the namespace {string} should survive deleting the derived snapshot and rebuilding")]
async fn check_ns_rebuild(w: &mut MonitorWorld, prefix: String) {
    let r = rig(w);
    let page = r
        .storage
        .list("extensions/filesquid-snapshot/", None, 1_000)
        .await
        .unwrap();
    for key in &page.keys {
        r.storage.delete(key).await.unwrap();
    }
    let manifest_key = StorageKey::new(SNAPSHOT_MANIFEST_KEY).unwrap();
    assert!(!r.storage.exists(&manifest_key).await.unwrap());
    let lib = r.lib();
    let repo_id = r.repo_id.clone();
    r.catalog
        .rebuild_from_storage(&lib, repo_id, "owner", "op-bdd-rebuild")
        .unwrap();
    let uri = format!("/api/v1/files/metadata/namespaces?library_id={}", r.lib_id);
    r.send(Method::GET, &uri, None).await;
    assert_eq!(r.last_status, StatusCode::OK.as_u16(), "{}", r.last_body);
    let list = r.last_body["namespaces"].as_array().expect("namespaces");
    assert!(list.iter().any(|n| n["prefix"] == prefix));
}

#[then(
    expr = "the deletion preview should report {int} file, {int} aggregate and {int} other aggregate named {string}"
)]
fn check_preview(w: &mut MonitorWorld, files: u64, aggs: u64, others: u64, title: String) {
    let r = rig(w);
    assert_eq!(r.last_status, StatusCode::OK.as_u16(), "{}", r.last_body);
    assert_eq!(r.last_body["file_count"], files);
    assert_eq!(r.last_body["aggregate_count"], aggs);
    assert_eq!(r.last_body["other_aggregates_total"], others);
    assert_eq!(r.last_body["other_aggregates"][0]["title"], title);
}

#[then(expr = "the file {string} should read as deleted while remaining at version {string}")]
fn check_file_deleted(w: &mut MonitorWorld, file: String, version: String) {
    let r = rig(w);
    let fid = r.ids.get(&file).cloned().expect("file id");
    assert_eq!(
        r.catalog
            .object_revision(&r.lib(), &fid)
            .unwrap()
            .as_deref(),
        Some(version.as_str())
    );
    let entry = r
        .catalog
        .file(&FileId::new(&fid).unwrap())
        .unwrap()
        .unwrap();
    assert!(entry.state.deletion.is_some());
}

#[then(expr = "the restored file should land in a new collection titled {string}")]
fn check_restored_untitled(w: &mut MonitorWorld, title: String) {
    let r = rig(w);
    let arr = r.last_body["result"]["restored_into"]
        .as_array()
        .expect("restored_into");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["title"], title);
}

#[then(expr = "folder {string} should still exist in the aggregate-route library")]
fn check_folder_exists(w: &mut MonitorWorld, folder: String) {
    let r = rig(w);
    let fid = r.ids.get(&folder).cloned().expect("folder id");
    assert!(r.catalog.object_revision(&r.lib(), &fid).unwrap().is_some());
}

#[then(expr = "folder {string} should no longer exist in the aggregate-route library")]
async fn check_folder_gone(w: &mut MonitorWorld, folder: String) {
    let r = rig(w);
    let fid = r.ids.get(&folder).cloned().expect("folder id");
    assert!(r.catalog.object_revision(&r.lib(), &fid).unwrap().is_none());
    let root = aggregate_object_root(&fid).unwrap();
    let decl = StorageKey::new(&format!("{root}/0=ocfl_object_1.1")).unwrap();
    assert!(!r.storage.exists(&decl).await.unwrap());
}
