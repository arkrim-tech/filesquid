//! Step definitions for `bounded_discovery_OCFL-S-004.feature` (IO-1.9).

use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use cucumber::{given, then, when};
use filesquid_ocfl::read::{DiscoveryBounds, ReadError, StorageRoot, Versions};
use filesquid_ocfl::storage::{
    complete_immediately, ByteRange, CompletedPart, DirEntries, FsBackend, ListPage, MemoryBackend,
    ObjectMeta, Precondition, StorageBackend, StorageError, StorageKey, UploadId, MAX_LIST_PAGE,
};
use filesquid_ocfl::validate::{validate_storage_root, ValidationReport};
use filesquid_ocfl::OcflError;

use crate::builder::{build, put, ObjectSpec};
use crate::{OcflWorld, Scratch};

/// Backend wrapper that records keys listed during discovery.
struct DiscoverySpy<B> {
    inner: B,
    listed_keys: Mutex<Vec<String>>,
}

impl<B: StorageBackend> DiscoverySpy<B> {
    fn new(inner: B) -> Self {
        Self {
            inner,
            listed_keys: Mutex::new(Vec::new()),
        }
    }

    fn reset(&self) {
        self.listed_keys.lock().expect("lock").clear();
    }

    fn listed_keys(&self) -> Vec<String> {
        self.listed_keys.lock().expect("lock").clone()
    }
}

impl<B: StorageBackend> StorageBackend for DiscoverySpy<B> {
    fn content_addressed_tags(&self) -> bool {
        self.inner.content_addressed_tags()
    }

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
        let entries = self.inner.list_dir(prefix, max_entries).await?;
        let base = prefix.strip_suffix('/').unwrap_or(prefix);
        let mut keys = self.listed_keys.lock().expect("lock");
        for file in &entries.files {
            let full = if base.is_empty() {
                file.clone()
            } else {
                format!("{base}/{file}")
            };
            keys.push(full);
        }
        Ok(entries)
    }

    async fn put(&self, key: &StorageKey, bytes: &[u8]) -> Result<ObjectMeta, StorageError> {
        self.inner.put(key, bytes).await
    }

    async fn put_if(
        &self,
        key: &StorageKey,
        bytes: &[u8],
        precondition: &Precondition,
    ) -> Result<ObjectMeta, StorageError> {
        self.inner.put_if(key, bytes, precondition).await
    }

    async fn get_range(&self, key: &StorageKey, range: ByteRange) -> Result<Vec<u8>, StorageError> {
        self.inner.get_range(key, range).await
    }

    async fn head(&self, key: &StorageKey) -> Result<ObjectMeta, StorageError> {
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
        let page = self.inner.list(prefix, start_after, limit).await?;
        let mut keys = self.listed_keys.lock().expect("lock");
        for k in &page.keys {
            keys.push(k.as_str().to_string());
        }
        Ok(page)
    }

    async fn delete(&self, key: &StorageKey) -> Result<(), StorageError> {
        self.inner.delete(key).await
    }

    async fn create_multipart(&self, key: &StorageKey) -> Result<UploadId, StorageError> {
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

enum DiscoveryBackend {
    Memory(DiscoverySpy<MemoryBackend>),
    Fs {
        backend: DiscoverySpy<FsBackend>,
        _scratch: Scratch,
    },
}

#[derive(Default)]
pub struct DiscoveryState {
    backend: Option<DiscoveryBackend>,
    object_roots: Vec<String>,
    discovered: Vec<String>,
    succeeded_pages: usize,
    page_error: Option<ReadError>,
    whole_error: Option<ReadError>,
    validation: Option<ValidationReport>,
    keys_before: BTreeSet<String>,
    keys_after: BTreeSet<String>,
}

impl fmt::Debug for DiscoveryState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiscoveryState")
            .field("discovered", &self.discovered)
            .field("page_error", &self.page_error)
            .field("whole_error", &self.whole_error)
            .finish_non_exhaustive()
    }
}

macro_rules! on_disc {
    ($world:expr, $b:ident => $body:expr) => {
        match $world
            .discovery
            .backend
            .as_ref()
            .expect("Given a discovery storage root")
        {
            DiscoveryBackend::Memory($b) => $body,
            DiscoveryBackend::Fs { backend: $b, .. } => $body,
        }
    };
}

fn ready<F: std::future::Future>(future: F) -> F::Output {
    complete_immediately(future).expect("ready")
}

fn one_version() -> ObjectSpec<'static> {
    ObjectSpec::new("urn:example:bdd", vec![vec![("a.txt", b"hello\n")]])
}

fn new_backend(kind: &str) -> DiscoveryBackend {
    match kind {
        "in-memory" => DiscoveryBackend::Memory(DiscoverySpy::new(MemoryBackend::new())),
        "local filesystem" => {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("ocfl-disc-bdd-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let fs = FsBackend::new(dir.join("root"), dir.join("staging")).expect("fs");
            DiscoveryBackend::Fs {
                backend: DiscoverySpy::new(fs),
                _scratch: Scratch(dir),
            }
        }
        other => panic!("unknown backend {other}"),
    }
}

fn snapshot_keys<B: StorageBackend>(backend: &B) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut after: Option<StorageKey> = None;
    loop {
        let page = ready(backend.list("", after.as_ref(), MAX_LIST_PAGE)).expect("list");
        for k in &page.keys {
            keys.insert(k.as_str().to_string());
        }
        match page.next {
            Some(next) => after = Some(next),
            None => return keys,
        }
    }
}

#[given(
    regex = r#"^a (in-memory|local filesystem) OCFL storage root holding the objects "([^"]+)", "([^"]+)" and "([^"]+)"$"#
)]
fn given_three_objects(world: &mut OcflWorld, kind: String, a: String, b: String, c: String) {
    world.discovery = DiscoveryState {
        backend: Some(new_backend(&kind)),
        object_roots: vec![a.clone(), b.clone(), c.clone()],
        ..DiscoveryState::default()
    };
    let spec = one_version();
    on_disc!(world, backend => {
        put(backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
        for root in [&a, &b, &c] {
            build(backend, root, &spec);
        }
        backend.reset();
    });
}

#[given(regex = r#"^an in-memory OCFL storage root holding the object "([^"]+)"$"#)]
fn given_one_object(world: &mut OcflWorld, root: String) {
    world.discovery = DiscoveryState {
        backend: Some(new_backend("in-memory")),
        object_roots: vec![root.clone()],
        ..DiscoveryState::default()
    };
    let spec = one_version();
    on_disc!(world, backend => {
        put(backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
        build(backend, &root, &spec);
        backend.reset();
    });
}

#[given(regex = r#"^an in-memory OCFL storage root holding (\d+) objects$"#)]
fn given_n_objects(world: &mut OcflWorld, count: usize) {
    world.discovery = DiscoveryState {
        backend: Some(new_backend("in-memory")),
        ..DiscoveryState::default()
    };
    let spec = one_version();
    on_disc!(world, backend => {
        put(backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
        for i in 0..count {
            build(backend, &format!("objs/o{i:02}"), &spec);
        }
        backend.reset();
    });
}

#[given(regex = r#"^an in-memory OCFL storage root holding (\d+) objects under "([^"]+)"$"#)]
fn given_n_objects_under(world: &mut OcflWorld, count: usize, dir: String) {
    world.discovery = DiscoveryState {
        backend: Some(new_backend("in-memory")),
        ..DiscoveryState::default()
    };
    let spec = one_version();
    on_disc!(world, backend => {
        put(backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
        for i in 0..count {
            build(backend, &format!("{dir}/o{i:02}"), &spec);
        }
        backend.reset();
    });
}

#[given(regex = r#"^an in-memory OCFL storage root with an object nested (\d+) levels deep$"#)]
fn given_deep_object(world: &mut OcflWorld, depth: usize) {
    world.discovery = DiscoveryState {
        backend: Some(new_backend("in-memory")),
        ..DiscoveryState::default()
    };
    let deep: String = (0..depth)
        .map(|i| format!("d{i}"))
        .collect::<Vec<_>>()
        .join("/");
    let spec = one_version();
    on_disc!(world, backend => {
        put(backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
        build(backend, &deep, &spec);
        backend.reset();
    });
}

#[given(regex = r#"^a stored file "([^"]+)" (?:directly )?in the storage root$"#)]
fn given_stored_file_in_root(world: &mut OcflWorld, path: String) {
    on_disc!(world, backend => {
        put(backend, "", &path, b"data\n");
        backend.reset();
    });
}

#[when(regex = r#"^I discover the storage root's object roots in pages of (\d+)$"#)]
async fn when_discover_pages(world: &mut OcflWorld, page_size: usize) {
    let bounds = DiscoveryBounds {
        max_page: page_size,
        ..DiscoveryBounds::DEFAULT
    };
    let mut all = Vec::new();
    let mut pages = 0usize;
    let mut max_seen = 0usize;
    on_disc!(world, backend => {
        let mut discovery = StorageRoot::discover_with_bounds(backend, bounds)
            .await
            .expect("discover");
        let mut after: Option<String> = None;
        loop {
            let page = discovery.next_page(after.as_deref()).await.expect("page");
            assert!(
                page.roots.len() <= page_size,
                "page exceeded limit {page_size}: {}",
                page.roots.len()
            );
            max_seen = max_seen.max(page.roots.len());
            pages += 1;
            all.extend(page.roots);
            match page.next {
                Some(next) => after = Some(next),
                None => break,
            }
        }
    });
    world.discovery.succeeded_pages = pages;
    world.discovery.discovered = all;
}

#[when("I open, validate and enumerate the storage root")]
async fn when_open_validate_enumerate(world: &mut OcflWorld) {
    on_disc!(world, backend => {
        world.discovery.keys_before = snapshot_keys(backend);
        let root = StorageRoot::open(backend).await.expect("open");
        world.discovery.discovered = root.objects().to_vec();
        world.discovery.validation = Some(validate_storage_root(backend).await.expect("validate"));
        let mut cursor = root.enumerate(Versions::Head);
        while let Some(item) = cursor.next_event().await {
            item.expect("committed state event");
        }
        world.discovery.keys_after = snapshot_keys(backend);
    });
}

#[when("I open and validate the storage root")]
async fn when_open_and_validate(world: &mut OcflWorld) {
    on_disc!(world, backend => {
        let root = StorageRoot::open(backend).await.expect("open");
        world.discovery.discovered = root.objects().to_vec();
        world.discovery.validation = Some(validate_storage_root(backend).await.expect("validate"));
    });
}

#[when(regex = r#"^I discover object roots in pages of (\d+) with a maximum of (\d+) objects$"#)]
async fn when_discover_bounded(world: &mut OcflWorld, max_page: usize, max_objects: usize) {
    let bounds = DiscoveryBounds {
        max_page,
        max_objects,
        ..DiscoveryBounds::DEFAULT
    };
    on_disc!(world, backend => {
        let mut discovery = StorageRoot::discover_with_bounds(backend, bounds)
            .await
            .expect("discover");
        let mut after: Option<String> = None;
        loop {
            match discovery.next_page(after.as_deref()).await {
                Ok(page) => {
                    world.discovery.succeeded_pages += 1;
                    world.discovery.discovered.extend(page.roots);
                    match page.next {
                        Some(next) => after = Some(next),
                        None => break,
                    }
                }
                Err(err) => {
                    world.discovery.page_error = Some(err);
                    break;
                }
            }
        }
        world.discovery.whole_error = StorageRoot::open_with_bounds(backend, bounds).await.err();
    });
}

#[when(
    regex = r#"^I open the whole storage root with a maximum of (\d+) entries per directory level$"#
)]
async fn when_open_dir_bound(world: &mut OcflWorld, max_dir_entries: usize) {
    let bounds = DiscoveryBounds {
        max_dir_entries,
        ..DiscoveryBounds::DEFAULT
    };
    on_disc!(world, backend => {
        world.discovery.whole_error = StorageRoot::open_with_bounds(backend, bounds).await.err();
    });
}

#[when("I open the storage root for discovery")]
async fn when_open_for_discovery(world: &mut OcflWorld) {
    on_disc!(world, backend => {
        world.discovery.whole_error = StorageRoot::open(backend).await.err();
    });
}

#[then(regex = r#"^the paged discovery should return "([^"]+)"$"#)]
fn then_paged_discovery_returns(world: &mut OcflWorld, expected: String) {
    assert_eq!(world.discovery.discovered.join(", "), expected);
}

#[then(
    regex = r#"^the paged discovery should return "([^"]+)" across (\d+) pages of at most (\d+) roots$"#
)]
fn then_paged_discovery_returns_paged(
    world: &mut OcflWorld,
    expected: String,
    expected_pages: usize,
    _max_per_page: usize,
) {
    assert_eq!(world.discovery.discovered.join(", "), expected);
    assert_eq!(world.discovery.succeeded_pages, expected_pages);
}

#[then("discovery should have listed no key inside any object")]
fn then_no_key_listed_inside_object(world: &mut OcflWorld) {
    let listed = on_disc!(world, backend => backend.listed_keys());
    for key in listed {
        for obj in &world.discovery.object_roots {
            let prefix = format!("{obj}/");
            assert!(
                !key.starts_with(&prefix),
                "discovery listed key {key:?} inside object {obj:?}"
            );
        }
    }
}

#[then("the storage root validation should have no errors")]
fn then_validation_no_errors(world: &mut OcflWorld) {
    let report = world.discovery.validation.as_ref().expect("validation");
    assert!(
        report.is_valid(),
        "unexpected errors: {:?}",
        report.errors()
    );
}

#[then("the storage root keys should be unchanged")]
fn then_keys_unchanged(world: &mut OcflWorld) {
    assert_eq!(world.discovery.keys_before, world.discovery.keys_after);
}

#[then(regex = r#"^the storage root validation should report OCFL code "([^"]+)"$"#)]
fn then_validation_code(world: &mut OcflWorld, code: String) {
    let report = world.discovery.validation.as_ref().expect("validation");
    assert!(
        report.error_codes().contains(code.as_str()),
        "expected {code}, got {:?}",
        report.errors()
    );
}

#[then(regex = r#"^the first (\d+) pages should succeed with (\d+) object roots$"#)]
fn then_first_pages_succeeded(world: &mut OcflWorld, pages: usize, roots: usize) {
    assert_eq!(world.discovery.succeeded_pages, pages);
    assert_eq!(world.discovery.discovered.len(), roots);
}

#[then(regex = r#"^the next page should fail with a limit error naming (\d+)$"#)]
fn then_next_page_limit(world: &mut OcflWorld, expected: u64) {
    let err = world.discovery.page_error.as_ref().expect("page error");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit, .. }) if *limit == expected
        ),
        "expected limit {expected}, got {err:?}"
    );
}

#[then(
    regex = r#"^opening the whole storage root with a maximum of (\d+) objects should fail with a limit error naming (\d+)$"#
)]
fn then_whole_limit(world: &mut OcflWorld, _max: u64, expected: u64) {
    let err = world.discovery.whole_error.as_ref().expect("whole error");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit, .. }) if *limit == expected
        ),
        "expected limit {expected}, got {err:?}"
    );
}

#[then(regex = r#"^the discovery should fail with a limit error naming (\d+)$"#)]
fn then_discovery_limit(world: &mut OcflWorld, expected: u64) {
    let err = world.discovery.whole_error.as_ref().expect("whole error");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit, .. }) if *limit == expected
        ),
        "expected limit {expected}, got {err:?}"
    );
}

#[then(regex = r#"^the discovery should be refused by the Git guard for "([^"]*)"$"#)]
fn then_discovery_git_guard(world: &mut OcflWorld, expected_root: String) {
    let err = world.discovery.whole_error.as_ref().expect("guard error");
    assert!(
        matches!(
            err,
            ReadError::Guard(OcflError::GitDirectoryForbidden { root }) if *root == expected_root
        ),
        "expected git guard for {expected_root:?}, got {err:?}"
    );
}
