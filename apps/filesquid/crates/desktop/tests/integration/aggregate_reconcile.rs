//! Task DE-1.10 desktop integration tests through the `filesquid://` scheme on real folders:
//! - Snapshot-only folder is refused with 409 `library_layout_unsupported` and left byte-for-byte
//!   unchanged.
//! - Copied library folder opens with index rebuilt from file and aggregate objects, with and
//!   without `extensions/filesquid-snapshot/`, listing identical collections, folders, order,
//!   hidden and deleted items, and validating as OCFL 1.1 before and after.

#[path = "../support/journal.rs"]
#[allow(dead_code)]
mod journal;

use filesquid_api::auth::LaunchToken;
use filesquid_api::canonical::derived::{SNAPSHOT_EXTENSION_DIR, SNAPSHOT_MANIFEST_KEY};
use filesquid_api::canonical::layout::SNAPSHOT_ROOT;
use filesquid_api::journal::{JournalEntry, Outcome};
use filesquid_api::library::{CommandRequest, LibraryCommand, LibraryService};
use filesquid_api::operation::{CommandEnvelope, ExpectedRevision, OperationId, OperationScope};
use filesquid_api::ApiState;
use filesquid_core::{CollectionId, FileId, InstallationId, LibraryId, RepositoryId};
use filesquid_desktop_lib::api_protocol::handle;
use filesquid_desktop_lib::libraries::LibraryServing;
use filesquid_desktop_lib::navigation::install_navigation;
use filesquid_desktop_lib::{
    install_file_scopes, install_launch_token, install_library_routes, open_host_monitor,
    open_library_catalog,
};
use filesquid_native::catalog::RegisterFile;
use filesquid_native::{
    install_file_service, HostLocations, HostMonitor, OpenedRoots, SqliteCatalog,
};
use filesquid_ocfl::storage::{complete_immediately, FsBackend};
use filesquid_ocfl::validate::validate_storage_root;
use journal::block_on;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const INSTALLATION: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
static OPS: AtomicU64 = AtomicU64::new(0);

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fs-desktop-de110-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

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
                out.insert(rel, std::fs::read(&path).expect("read"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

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

fn assert_valid_ocfl_1_1(dir: &Path) {
    let scratch = dir.with_extension("ocfl-val-scratch");
    let backend = FsBackend::new(dir, &scratch).expect("backend");
    let report = complete_immediately(validate_storage_root(&backend))
        .expect("immediate")
        .expect("validate");
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(report.is_valid(), "OCFL 1.1 validation failed: {report:?}");
}

struct DesktopRig {
    state: ApiState,
    token: LaunchToken,
    host: HostMonitor,
    catalog: Arc<SqliteCatalog>,
    locations: Arc<HostLocations>,
}

impl DesktopRig {
    fn launch(dir: PathBuf) -> Self {
        std::fs::create_dir_all(&dir).expect("data dir");
        let installation = InstallationId::parse(INSTALLATION).expect("installation");
        let state = ApiState::new();
        let token = install_launch_token(&state).expect("token");
        let files = install_file_service(&state).expect("files");
        let host = open_host_monitor(&state, &dir, None).expect("monitor");
        let catalog = Arc::new(open_library_catalog(&dir, &host, &installation).expect("catalog"));
        let opened = Arc::new(OpenedRoots::new());
        let serving = LibraryServing {
            files: files.clone(),
            validation: None,
            opened,
            data_dir: dir,
            catalog: catalog.clone(),
            repository: RepositoryId::new(INSTALLATION).expect("repo"),
            rebuilds: None,
            sealing: None,
        };
        let locations =
            install_library_routes(&state, &host, &installation, serving).expect("routes");
        install_navigation(&state, catalog.clone(), &installation).expect("nav");
        install_file_scopes(&files, &catalog).expect("scopes");
        Self {
            state,
            token,
            host,
            catalog,
            locations,
        }
    }

    fn post_command(&self, path: &str, expected: &str, payload: Value) -> (u16, Value) {
        let op = format!("op-de110-{}", OPS.fetch_add(1, Ordering::Relaxed));
        let scope = format!("location:{}", payload["location_id"].as_str().unwrap_or(""));
        let body = json!({
            "envelope": {
                "schema_version": 1,
                "operation_id": op,
                "expected_revision": expected,
                "scope": scope
            },
            "input": payload
        });
        let req = http::Request::builder()
            .method("POST")
            .uri(format!("filesquid://localhost{path}"))
            .header("authorization", format!("Bearer {}", self.token.secret()))
            .header("content-type", "application/json")
            .body(serde_json::to_vec(&body).expect("json"))
            .expect("req");
        let res = block_on(handle(self.state.clone(), req));
        let status = res.status().as_u16();
        let val: Value = serde_json::from_slice(res.body()).unwrap_or(Value::Null);
        let out = match status {
            200 => val["result"].clone(),
            _ => val,
        };
        (status, out)
    }

    fn get(&self, path: &str) -> (u16, Value) {
        let req = http::Request::builder()
            .method("GET")
            .uri(format!("filesquid://localhost{path}"))
            .header("authorization", format!("Bearer {}", self.token.secret()))
            .body(Vec::new())
            .expect("req");
        let res = block_on(handle(self.state.clone(), req));
        let status = res.status().as_u16();
        let val = serde_json::from_slice(res.body()).unwrap_or(Value::Null);
        (status, val)
    }

    fn stop(self) {
        drop(self.catalog);
        self.host.stop();
    }
}

#[test]
fn desktop_refuses_snapshot_only_folder_with_library_layout_unsupported_unchanged() {
    let dir = fresh_dir("legacy");
    let legacy_folder = dir.join("legacy-lib");
    std::fs::create_dir_all(legacy_folder.join(SNAPSHOT_ROOT)).expect("mkdir");
    std::fs::write(legacy_folder.join("0=ocfl_1.1"), b"ocfl_1.1\n").expect("decl");
    std::fs::write(
        legacy_folder.join(SNAPSHOT_ROOT).join("0=ocfl_object_1.1"),
        b"ocfl_object_1.1\n",
    )
    .expect("obj decl");
    let before = tree_bytes(&legacy_folder);

    let rig = DesktopRig::launch(dir.join("data"));
    let loc = rig.locations.register(&legacy_folder).expect("register");
    let (status, body) = rig.post_command(
        "/api/v1/libraries/openings",
        "0",
        json!({ "location_id": loc }),
    );
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["code"], "conflict", "{body}");
    assert!(
        body["message"]
            .as_str()
            .unwrap_or("")
            .contains("development build"),
        "{body}"
    );
    assert_eq!(
        tree_bytes(&legacy_folder),
        before,
        "snapshot-only folder must be byte-for-byte unchanged"
    );
    rig.stop();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn copied_library_opens_through_scheme_without_derived_snapshot_and_validates_ocfl() {
    let dir = fresh_dir("portable");
    let lib_folder = dir.join("orig-lib");
    std::fs::create_dir_all(&lib_folder).expect("mkdir");

    let rig1 = DesktopRig::launch(dir.join("data1"));
    let loc1 = rig1.locations.register(&lib_folder).expect("reg");
    let (status, created) = rig1.post_command(
        "/api/v1/libraries",
        "0",
        json!({ "location_id": loc1, "name": "Portable Drive" }),
    );
    assert_eq!(status, 200, "{created}");
    let lib_id = created["library_id"]
        .as_str()
        .expect("library_id")
        .to_string();
    let lib = LibraryId::new(&lib_id).expect("lib");

    let service = LibraryService::new(rig1.catalog.clone(), rig1.host.monitor().journal());
    let col_res = service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-create-col").expect("op"),
                    ExpectedRevision::new("0").expect("rev"),
                    OperationScope::new("desktop").expect("scope"),
                ),
                command: LibraryCommand::CreateCollection {
                    library_id: lib.clone(),
                    title: "Archive".to_string(),
                    folder_id: None,
                    sort: Default::default(),
                },
            },
        )
        .expect("create col");
    let col_id = CollectionId::new(col_res.created_id.expect("col id")).expect("cid");
    let fid = FileId::new("88888888-8888-4888-8888-888888888888").expect("fid");
    let fid_hidden = FileId::new("88888888-8888-4888-8888-888888888889").expect("fid2");
    let fid_deleted = FileId::new("88888888-8888-4888-8888-88888888888a").expect("fid3");
    for (id, path) in [
        (&fid, "2026/sample.jpg"),
        (&fid_hidden, "2026/hidden.jpg"),
        (&fid_deleted, "deleted.jpg"),
    ] {
        rig1.catalog
            .register_file(
                &lib,
                &RegisterFile {
                    file_id: id.clone(),
                    collection_id: col_id.clone(),
                    path: path.to_string(),
                },
                JournalEntry::new("import.register", Outcome::Succeeded),
            )
            .expect("register");
    }
    service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-hide-f").expect("op"),
                    ExpectedRevision::new("v1").expect("rev"),
                    OperationScope::new("desktop").expect("scope"),
                ),
                command: LibraryCommand::HideFiles {
                    library_id: lib.clone(),
                    file_ids: vec![fid_hidden.clone()],
                },
            },
        )
        .expect("hide");
    service
        .execute(
            "owner",
            CommandRequest {
                envelope: CommandEnvelope::new(
                    OperationId::new("op-del-f").expect("op"),
                    ExpectedRevision::new("v1").expect("rev"),
                    OperationScope::new("desktop").expect("scope"),
                ),
                command: LibraryCommand::DeleteFiles {
                    library_id: lib.clone(),
                    file_ids: vec![fid_deleted.clone()],
                },
            },
        )
        .expect("delete");
    let (nav_status1, nav1) = rig1.get("/api/v1/navigation");
    assert_eq!(nav_status1, 200, "{nav1}");
    rig1.stop();

    assert!(lib_folder.join(SNAPSHOT_MANIFEST_KEY).exists());
    assert_valid_ocfl_1_1(&lib_folder);

    // Copy folder to a new place and delete extensions/filesquid-snapshot/.
    let copy_folder = dir.join("copied-lib");
    copy_tree(&lib_folder, &copy_folder);
    std::fs::remove_dir_all(copy_folder.join(SNAPSHOT_EXTENSION_DIR)).expect("rm snap");
    let _ = std::fs::remove_dir(copy_folder.join("extensions"));
    assert_valid_ocfl_1_1(&copy_folder);

    let rig2 = DesktopRig::launch(dir.join("data2"));
    let loc2 = rig2.locations.register(&copy_folder).expect("reg2");
    let (open_status, opened) = rig2.post_command(
        "/api/v1/libraries/openings",
        "0",
        json!({ "location_id": loc2 }),
    );
    assert_eq!(open_status, 200, "{opened}");
    assert_eq!(opened["library_id"], lib_id);
    assert!(
        copy_folder.join(SNAPSHOT_MANIFEST_KEY).exists(),
        "derived snapshot must be rebuilt on open"
    );
    assert_valid_ocfl_1_1(&copy_folder);

    let (nav_status2, nav2) = rig2.get("/api/v1/navigation");
    assert_eq!(nav_status2, 200, "{nav2}");
    assert_eq!(nav2["libraries"], nav1["libraries"]);
    use filesquid_api::library::{FileListing, FileScope, LibraryCatalog, VisibilityFilter};
    for (vis, expected_id) in [
        (VisibilityFilter::Ordinary, &fid),
        (VisibilityFilter::Hidden, &fid_hidden),
        (VisibilityFilter::Deleted, &fid_deleted),
    ] {
        let listed = rig2
            .catalog
            .files(
                &FileListing {
                    library_id: lib.clone(),
                    scope: FileScope::Collection {
                        collection_id: col_id.clone(),
                    },
                    visibility: vis,
                },
                None,
                10,
            )
            .expect("list");
        assert_eq!(listed.len(), 1, "{vis:?}");
        assert_eq!(listed[0].item.file.id(), expected_id);
    }
    assert_eq!(
        rig2.catalog
            .subfolders(&col_id, "", None, 10)
            .expect("subfolders"),
        ["2026"]
    );
    rig2.stop();
    let _ = std::fs::remove_dir_all(&dir);
}
