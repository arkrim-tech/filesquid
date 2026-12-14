//! Integration tests for bounded, paged object-root discovery (IO-1.9,
//! OCFL-S-004 amended 2026-12-12, OCFL-S-001, OCFL-S-003).

#[path = "../support/object_builder.rs"]
mod builder;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use builder::{build, put, ObjectSpec};
use filesquid_ocfl::digest::DigestAlgorithm;
use filesquid_ocfl::inventory::{sidecar_contents, INVENTORY_FILE};
use filesquid_ocfl::read::{
    DiscoveryBounds, Object, ReadError, StorageRoot, Versions, MAX_DIR_ENTRIES,
    MAX_DISCOVERY_DEPTH, MAX_OBJECT_ROOTS_PAGE, MAX_STORAGE_ROOT_OBJECTS,
};
use filesquid_ocfl::storage::{
    complete_immediately, ByteRange, CompletedPart, DirEntries, FsBackend, ListPage, MemoryBackend,
    ObjectMeta, Precondition, StorageBackend, StorageError, StorageKey, UploadId, MAX_LIST_PAGE,
};
use filesquid_ocfl::validate::{validate_object, validate_storage_root};
use filesquid_ocfl::OcflError;

fn ready<F: std::future::Future>(future: F) -> F::Output {
    complete_immediately(future).expect("ready")
}

fn three_versions() -> ObjectSpec<'static> {
    ObjectSpec::new(
        "urn:example:obj",
        vec![
            vec![("a.txt", b"a1"), ("b.txt", b"b1")],
            vec![("a.txt", b"a1"), ("c.txt", b"b1"), ("d.txt", b"d2")],
            vec![("a.txt", b"a3"), ("c.txt", b"b1")],
        ],
    )
}

/// Scratch directory under Cargo's target tmpdir, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("ocfl-discovery-{label}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let root = self.0.join("root");
        if let Ok(entries) = fs::read_dir(&root) {
            let subdirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            if subdirs.len() >= 16 {
                let threads = 8usize;
                std::thread::scope(|scope| {
                    for t in 0..threads {
                        let subdirs = &subdirs;
                        scope.spawn(move || {
                            for p in subdirs.iter().skip(t).step_by(threads) {
                                let _ = if p.is_dir() {
                                    fs::remove_dir_all(p)
                                } else {
                                    fs::remove_file(p)
                                };
                            }
                        });
                    }
                });
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A valid one-version OCFL 1.1 object's minimal files (precomputed bytes).
struct OneVersionTemplate {
    declaration: &'static [u8],
    inventory: Vec<u8>,
    sidecar: Vec<u8>,
    content: &'static [u8],
}

impl OneVersionTemplate {
    fn new() -> Self {
        let content = b"hello\n";
        let digest = DigestAlgorithm::Sha256.digest_hex(content);
        let inventory = format!(
            "{{\
            \"digestAlgorithm\":\"sha256\",\
            \"head\":\"v1\",\
            \"id\":\"urn:example:scale\",\
            \"manifest\":{{\"{digest}\":[\"v1/content/a.txt\"]}},\
            \"type\":\"https://ocfl.io/1.1/spec/#inventory\",\
            \"versions\":{{\"v1\":{{\
                \"created\":\"2026-12-12T00:00:00Z\",\
                \"state\":{{\"{digest}\":[\"a.txt\"]}}\
            }}}}\
            }}"
        )
        .into_bytes();
        let sidecar = sidecar_contents(DigestAlgorithm::Sha256, &inventory).into_bytes();
        Self {
            declaration: b"ocfl_object_1.1\n",
            inventory,
            sidecar,
            content,
        }
    }
}

/// Backend wrapper that records every `list`, `list_dir`, `exists`,
/// `get_range`, and `head` call, plus every key returned by `list` / `list_dir`.
struct ListingSpy<B> {
    inner: B,
    list_prefixes: Mutex<Vec<String>>,
    list_dir_prefixes: Mutex<Vec<String>>,
    exists_keys: Mutex<Vec<String>>,
    listed_keys: Mutex<Vec<String>>,
    read_keys: Mutex<Vec<String>>,
}

impl<B: StorageBackend> ListingSpy<B> {
    fn new(inner: B) -> Self {
        Self {
            inner,
            list_prefixes: Mutex::new(Vec::new()),
            list_dir_prefixes: Mutex::new(Vec::new()),
            exists_keys: Mutex::new(Vec::new()),
            listed_keys: Mutex::new(Vec::new()),
            read_keys: Mutex::new(Vec::new()),
        }
    }

    fn reset(&self) {
        self.list_prefixes.lock().expect("lock").clear();
        self.list_dir_prefixes.lock().expect("lock").clear();
        self.exists_keys.lock().expect("lock").clear();
        self.listed_keys.lock().expect("lock").clear();
        self.read_keys.lock().expect("lock").clear();
    }

    fn list_prefixes(&self) -> Vec<String> {
        self.list_prefixes.lock().expect("lock").clone()
    }

    fn exists_keys(&self) -> Vec<String> {
        self.exists_keys.lock().expect("lock").clone()
    }

    fn listed_keys(&self) -> Vec<String> {
        self.listed_keys.lock().expect("lock").clone()
    }

    fn list_dir_prefixes(&self) -> Vec<String> {
        self.list_dir_prefixes.lock().expect("lock").clone()
    }

    fn read_keys(&self) -> Vec<String> {
        self.read_keys.lock().expect("lock").clone()
    }
}

impl<B: StorageBackend> StorageBackend for ListingSpy<B> {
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
        self.list_dir_prefixes
            .lock()
            .expect("lock")
            .push(prefix.to_string());
        let entries = self.inner.list_dir(prefix, max_entries).await?;
        let base = prefix.strip_suffix('/').unwrap_or(prefix);
        let mut keys = self.listed_keys.lock().expect("lock");
        for f in &entries.files {
            let full = if base.is_empty() {
                f.clone()
            } else {
                format!("{base}/{f}")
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
        self.read_keys
            .lock()
            .expect("lock")
            .push(key.as_str().to_string());
        self.inner.get_range(key, range).await
    }

    async fn head(&self, key: &StorageKey) -> Result<ObjectMeta, StorageError> {
        self.read_keys
            .lock()
            .expect("lock")
            .push(key.as_str().to_string());
        self.inner.head(key).await
    }

    async fn exists(&self, key: &StorageKey) -> Result<bool, StorageError> {
        self.exists_keys
            .lock()
            .expect("lock")
            .push(key.as_str().to_string());
        self.inner.exists(key).await
    }

    async fn list(
        &self,
        prefix: &str,
        start_after: Option<&StorageKey>,
        limit: usize,
    ) -> Result<ListPage, StorageError> {
        self.list_prefixes
            .lock()
            .expect("lock")
            .push(prefix.to_string());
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

/// Collect every key currently stored in `backend`.
fn all_keys<B: StorageBackend>(backend: &B) -> BTreeSet<String> {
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

/// Drain every page from `StorageRoot::discover`, asserting strict lexical
/// order and at most `MAX_OBJECT_ROOTS_PAGE` roots per page.
fn collect_all_pages<B: StorageBackend>(backend: &B) -> Vec<String> {
    let mut discovery = ready(StorageRoot::discover(backend)).expect("discover");
    let mut all = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0usize;
    loop {
        let page = ready(discovery.next_page(after.as_deref())).expect("page");
        assert!(page.roots.len() <= MAX_OBJECT_ROOTS_PAGE);
        for root in &page.roots {
            if let Some(prev) = all.last() {
                assert!(prev < root, "out of lexical order: {prev:?} >= {root:?}");
            }
            all.push(root.clone());
        }
        pages += 1;
        match page.next {
            Some(next) => {
                assert_eq!(page.roots.last(), Some(&next));
                after = Some(next);
            }
            None => break,
        }
    }
    assert!(pages >= 1);
    all
}

#[test]
fn named_constants_meet_srs_requirements() {
    const {
        assert!(MAX_DISCOVERY_DEPTH == 64);
        assert!(MAX_STORAGE_ROOT_OBJECTS >= 1_000_000);
        assert!(MAX_DIR_ENTRIES > MAX_STORAGE_ROOT_OBJECTS);
        assert!(MAX_OBJECT_ROOTS_PAGE > 0);
    }
}

#[test]
fn hundred_thousand_objects_open_and_page_on_memory_backend() {
    const COUNT: usize = 100_000;
    let backend = MemoryBackend::new();
    let tpl = OneVersionTemplate::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    for i in 0..COUNT {
        let bucket = i % 256;
        let root = format!("b{bucket:02x}/obj-{i:06}");
        put(&backend, &root, "0=ocfl_object_1.1", tpl.declaration);
        put(&backend, &root, INVENTORY_FILE, &tpl.inventory);
        put(&backend, &root, "inventory.json.sha256", &tpl.sidecar);
        put(&backend, &root, "v1/inventory.json", &tpl.inventory);
        put(&backend, &root, "v1/inventory.json.sha256", &tpl.sidecar);
        put(&backend, &root, "v1/content/a.txt", tpl.content);
    }
    let discovered = collect_all_pages(&backend);
    assert_eq!(discovered.len(), COUNT);
    let unique: BTreeSet<&String> = discovered.iter().collect();
    assert_eq!(unique.len(), COUNT);
    let whole = ready(StorageRoot::open(&backend)).expect("whole-list open");
    assert_eq!(whole.objects().len(), COUNT);
    assert_eq!(whole.objects(), discovered.as_slice());
}

#[test]
fn hundred_thousand_objects_open_and_page_on_fs_backend() {
    const COUNT: usize = 100_000;
    const BUCKETS: usize = 256;
    let scratch = Scratch::new("100k-fs");
    let root_dir = scratch.0.join("root");
    fs::create_dir_all(&root_dir).expect("root");
    fs::write(root_dir.join("0=ocfl_1.1"), b"ocfl_1.1\n").expect("decl");
    let tpl = OneVersionTemplate::new();
    // Create 256 buckets across threads so 100,000 real 1-version OCFL objects
    // (> 1,000,000 directory entries total) build quickly without fsync.
    let threads = 8usize;
    std::thread::scope(|scope| {
        for t in 0..threads {
            let root_dir = &root_dir;
            let tpl = &tpl;
            scope.spawn(move || {
                for bucket in (t..BUCKETS).step_by(threads) {
                    let bdir = root_dir.join(format!("b{bucket:02x}"));
                    fs::create_dir_all(&bdir).expect("bucket");
                    let mut i = bucket;
                    while i < COUNT {
                        let odir = bdir.join(format!("obj-{i:06}"));
                        let cdir = odir.join("v1/content");
                        fs::create_dir_all(&cdir).expect("obj dir");
                        fs::write(odir.join("0=ocfl_object_1.1"), tpl.declaration).expect("decl");
                        fs::write(odir.join(INVENTORY_FILE), &tpl.inventory).expect("inv");
                        fs::write(odir.join("inventory.json.sha256"), &tpl.sidecar).expect("sc");
                        fs::write(cdir.join("a.txt"), tpl.content).expect("a");
                        i += BUCKETS;
                    }
                }
            });
        }
    });

    let backend = FsBackend::new(&root_dir, scratch.0.join("staging")).expect("fs backend");
    let discovered = collect_all_pages(&backend);
    assert_eq!(discovered.len(), COUNT);
    let unique: BTreeSet<&String> = discovered.iter().collect();
    assert_eq!(unique.len(), COUNT);
    // Spot-check that discovered objects are real, valid OCFL 1.1 objects.
    let sample = ready(Object::open(&backend, &discovered[0])).expect("open sample");
    assert_eq!(sample.id(), "urn:example:scale");
}

#[test]
fn counting_backend_shows_zero_keys_listed_inside_objects() {
    let inner = MemoryBackend::new();
    put(&inner, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    build(&inner, "ab/obj1", &three_versions());
    build(&inner, "cd/ef/obj2", &three_versions());
    let spy = ListingSpy::new(inner);
    spy.reset();

    let discovered = collect_all_pages(&spy);
    assert_eq!(discovered, ["ab/obj1", "cd/ef/obj2"]);

    for key in spy.listed_keys() {
        assert!(
            !key.starts_with("ab/obj1/") && !key.starts_with("cd/ef/obj2/"),
            "discovery listed key inside an object: {key}"
        );
    }
    for prefix in spy.list_dir_prefixes() {
        assert!(
            !prefix.starts_with("ab/obj1") && !prefix.starts_with("cd/ef/obj2"),
            "discovery called list_dir inside an object: {prefix}"
        );
    }
    for key in spy.read_keys() {
        assert!(
            !key.starts_with("ab/obj1/") && !key.starts_with("cd/ef/obj2/"),
            "discovery read key inside an object: {key}"
        );
    }
    for prefix in spy.list_prefixes() {
        assert!(
            prefix.ends_with("/.git/"),
            "unexpected list prefix during discovery: {prefix}"
        );
    }
    for key in spy.exists_keys() {
        assert!(
            key.ends_with("/0=ocfl_object_1.1") || key.ends_with("/.git"),
            "unexpected exists probe during discovery: {key}"
        );
    }
}

#[test]
fn stateless_discover_objects_page_and_with_bounds_work() {
    let backend = MemoryBackend::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    for i in 0..4 {
        build(&backend, &format!("objs/o{i:02}"), &three_versions());
    }

    let p1 = ready(StorageRoot::discover_objects_page(&backend, None, 2)).expect("page 1");
    assert_eq!(p1.roots, ["objs/o00", "objs/o01"]);
    assert_eq!(p1.next.as_deref(), Some("objs/o01"));

    // Final full page should return next: None without an extra empty page.
    let p2 = ready(StorageRoot::discover_objects_page(
        &backend,
        p1.next.as_deref(),
        2,
    ))
    .expect("page 2");
    assert_eq!(p2.roots, ["objs/o02", "objs/o03"]);
    assert_eq!(p2.next, None);

    // limit above MAX_OBJECT_ROOTS_PAGE is refused.
    let too_big = ready(StorageRoot::discover_objects_page(
        &backend,
        None,
        MAX_OBJECT_ROOTS_PAGE + 1,
    ))
    .expect_err("limit above MAX_OBJECT_ROOTS_PAGE");
    assert!(
        matches!(
            too_big,
            ReadError::Storage(StorageError::LimitExceeded { .. })
        ),
        "{too_big:?}"
    );

    // Stateless call with lowered bounds fails on the page reaching max_objects + 1.
    let bounds = DiscoveryBounds {
        max_page: 2,
        max_objects: 3,
        ..DiscoveryBounds::DEFAULT
    };
    let b1 = ready(StorageRoot::discover_objects_page_with_bounds(
        &backend, None, bounds,
    ))
    .expect("b1");
    assert_eq!(b1.roots, ["objs/o00", "objs/o01"]);
    let b2 = ready(StorageRoot::discover_objects_page_with_bounds(
        &backend,
        b1.next.as_deref(),
        bounds,
    ))
    .expect_err("b2 hits max_objects = 3");
    assert!(
        matches!(
            b2,
            ReadError::Storage(StorageError::LimitExceeded { limit: 3, .. })
        ),
        "{b2:?}"
    );
}

#[test]
fn object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial() {
    let backend = MemoryBackend::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    for i in 0..6 {
        build(&backend, &format!("objs/o{i:02}"), &three_versions());
    }
    let bounds = DiscoveryBounds {
        max_page: 2,
        max_objects: 5,
        ..DiscoveryBounds::DEFAULT
    };

    // Paged discovery: first two pages succeed and remain valid; third page hits
    // max_objects = 5 on the 6th object and fails with LimitExceeded naming the bound.
    let mut discovery =
        ready(StorageRoot::discover_with_bounds(&backend, bounds)).expect("discover");
    let p1 = ready(discovery.next_page(None)).expect("page 1");
    assert_eq!(p1.roots, ["objs/o00", "objs/o01"]);
    assert_eq!(p1.next.as_deref(), Some("objs/o01"));

    let p2 = ready(discovery.next_page(p1.next.as_deref())).expect("page 2");
    assert_eq!(p2.roots, ["objs/o02", "objs/o03"]);
    assert_eq!(p2.next.as_deref(), Some("objs/o03"));

    let p3 = ready(discovery.next_page(p2.next.as_deref())).expect_err("page 3 hits bound");
    assert!(
        matches!(
            p3,
            ReadError::Storage(StorageError::LimitExceeded { limit: 5, .. })
        ),
        "{p3:?}"
    );

    // Also test exact multiple of page size (max_objects = 4, max_page = 2, 5 objects).
    let exact_bounds = DiscoveryBounds {
        max_page: 2,
        max_objects: 4,
        ..DiscoveryBounds::DEFAULT
    };
    let mut d2 =
        ready(StorageRoot::discover_with_bounds(&backend, exact_bounds)).expect("discover");
    let e1 = ready(d2.next_page(None)).expect("e1");
    assert_eq!(e1.roots, ["objs/o00", "objs/o01"]);
    let e2 = ready(d2.next_page(e1.next.as_deref())).expect("e2");
    assert_eq!(e2.roots, ["objs/o02", "objs/o03"]);
    assert!(
        e2.next.is_some(),
        "must never answer a partly discovered storage root as complete"
    );
    let e3 = ready(d2.next_page(e2.next.as_deref())).expect_err("e3 hits bound");
    assert!(
        matches!(
            e3,
            ReadError::Storage(StorageError::LimitExceeded { limit: 4, .. })
        ),
        "{e3:?}"
    );

    // Whole-list call fails as a whole with no partial list.
    let whole =
        ready(StorageRoot::open_with_bounds(&backend, bounds)).expect_err("whole-list must fail");
    assert!(
        matches!(
            whole,
            ReadError::Storage(StorageError::LimitExceeded { limit: 5, .. })
        ),
        "{whole:?}"
    );
}

#[test]
fn directory_level_entry_bound_is_refused_on_memory_and_fs() {
    let mem = MemoryBackend::new();
    put(&mem, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    for i in 0..5 {
        build(&mem, &format!("dir/o{i}"), &three_versions());
    }
    let bounds = DiscoveryBounds {
        max_dir_entries: 4,
        ..DiscoveryBounds::DEFAULT
    };
    let err = ready(StorageRoot::open_with_bounds(&mem, bounds)).expect_err("mem dir bound");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit: 4, .. })
        ),
        "{err:?}"
    );

    let scratch = Scratch::new("dir-bound");
    let fs_backend = FsBackend::new(scratch.0.join("root"), scratch.0.join("staging")).expect("fs");
    put(&fs_backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    for i in 0..5 {
        build(&fs_backend, &format!("dir/o{i}"), &three_versions());
    }
    let err = ready(StorageRoot::open_with_bounds(&fs_backend, bounds)).expect_err("fs dir bound");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit: 4, .. })
        ),
        "{err:?}"
    );
}

#[test]
fn hierarchy_deeper_than_64_is_refused() {
    let backend = MemoryBackend::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    let deep: String = (0..65)
        .map(|i| format!("d{i}"))
        .collect::<Vec<_>>()
        .join("/");
    build(&backend, &deep, &three_versions());

    let err = ready(StorageRoot::open(&backend)).expect_err("depth 65 refused");
    assert!(
        matches!(
            err,
            ReadError::Storage(StorageError::LimitExceeded { limit: 64, .. })
        ),
        "{err:?}"
    );
}

#[test]
fn extensions_directory_is_accepted_not_searched_never_written_and_validated() {
    let backend = MemoryBackend::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    put(&backend, "", "filesquid-snapshot.md", b"local extension\n");
    put(
        &backend,
        "",
        "extensions/filesquid-snapshot/snapshot.json",
        b"{}",
    );
    // Even if an extension sub-directory happens to contain a lookalike file,
    // extensions/ is NOT searched for objects.
    put(
        &backend,
        "",
        "extensions/filesquid-snapshot/0=ocfl_object_1.1",
        b"ocfl_object_1.1\n",
    );
    build(&backend, "ab/obj1", &three_versions());

    let before = all_keys(&backend);

    let root = ready(StorageRoot::open(&backend)).expect("open with extensions/");
    assert_eq!(root.objects(), ["ab/obj1"]);

    let report = ready(validate_storage_root(&backend)).expect("validate storage root");
    assert!(
        report.is_valid(),
        "valid extensions/ has no errors: {:?}",
        report.errors()
    );
    assert!(
        report.warning_codes().contains("W016"),
        "unregistered extension name reports W016: {:?}",
        report.warnings()
    );

    let mut cursor = root.enumerate(Versions::Head);
    while let Some(item) = ready(cursor.next_event()) {
        item.expect("committed state event");
    }

    let after = all_keys(&backend);
    assert_eq!(
        before, after,
        "open, validation, and enumeration never write"
    );

    // Now place a file directly in extensions/: open still succeeds, and
    // storage-root validation reports E112.
    put(&backend, "", "extensions/stray.txt", b"not a directory\n");
    let root2 = ready(StorageRoot::open(&backend)).expect("open with file in extensions/");
    assert_eq!(root2.objects(), ["ab/obj1"]);

    let report2 = ready(validate_storage_root(&backend)).expect("validate with stray file");
    assert!(!report2.is_valid());
    assert!(
        report2.error_codes().contains("E112"),
        "expected E112 for file directly in extensions/: {:?}",
        report2.errors()
    );
}

#[test]
fn guards_above_objects_fail_at_open_and_guards_inside_objects_fail_on_object_access() {
    // 1. .git above object roots is refused at StorageRoot::open.
    let mem = MemoryBackend::new();
    put(&mem, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    build(&mem, "ab/obj1", &three_versions());
    put(&mem, "", "ab/.git/HEAD", b"ref: refs/heads/main\n");
    let err = ready(StorageRoot::open(&mem)).expect_err(".git above object root");
    assert!(
        matches!(err, ReadError::Guard(OcflError::GitDirectoryForbidden { ref root }) if root == "ab"),
        "{err:?}"
    );

    // 2. Empty directory and symlink inside an object on FsBackend:
    // StorageRoot::open does not read inside the object, and opening,
    // validating, or enumerating that object refuses it.
    let scratch = Scratch::new("guards-inside");
    let fs_backend = FsBackend::new(scratch.0.join("root"), scratch.0.join("staging")).expect("fs");
    put(&fs_backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    build(&fs_backend, "ab/obj1", &three_versions());
    fs::create_dir_all(fs_backend.root().join("ab/obj1/v1/content/empty")).expect("empty dir");

    let root = ready(StorageRoot::open(&fs_backend)).expect("open stops at object root");
    assert_eq!(root.objects(), ["ab/obj1"]);

    let open_err = ready(root.open_object("ab/obj1")).expect_err("open refuses empty dir");
    assert!(
        matches!(
            open_err,
            ReadError::Storage(StorageError::EmptyDirectoryForbidden { .. })
        ),
        "{open_err:?}"
    );

    let report = ready(validate_object(&fs_backend, "ab/obj1")).expect("validate");
    assert!(report.error_codes().contains("E024"));

    let mut cursor = root.enumerate(Versions::Head);
    let item = ready(cursor.next_event()).expect("event");
    assert!(item.is_err(), "enumeration reports the broken object");

    #[cfg(unix)]
    {
        fs::remove_dir(fs_backend.root().join("ab/obj1/v1/content/empty")).expect("rm empty");
        let outside = scratch.0.join("outside.txt");
        fs::write(&outside, b"outside").expect("outside");
        std::os::unix::fs::symlink(
            &outside,
            fs_backend.root().join("ab/obj1/v1/content/link.txt"),
        )
        .expect("symlink");

        let root_with_link =
            ready(StorageRoot::open(&fs_backend)).expect("open stops at object root");
        assert_eq!(root_with_link.objects(), ["ab/obj1"]);

        let link_err =
            ready(root_with_link.open_object("ab/obj1")).expect_err("open refuses symlink");
        assert!(
            matches!(
                link_err,
                ReadError::Storage(StorageError::SymlinkForbidden { .. })
            ),
            "{link_err:?}"
        );

        let link_report = ready(validate_object(&fs_backend, "ab/obj1")).expect("validate link");
        assert!(link_report.error_codes().contains("E090"));

        let mut link_cursor = root_with_link.enumerate(Versions::Head);
        let link_item = ready(link_cursor.next_event()).expect("event");
        assert!(link_item.is_err(), "enumeration reports symlinked object");
    }
}

#[test]
fn lexical_order_handles_prefix_siblings_with_hyphens() {
    let backend = MemoryBackend::new();
    put(&backend, "", "0=ocfl_1.1", b"ocfl_1.1\n");
    build(&backend, "ab/obj1", &three_versions());
    build(&backend, "ab-2", &three_versions());
    build(&backend, "ab-1/obj0", &three_versions());
    let discovered = collect_all_pages(&backend);
    assert_eq!(discovered, ["ab-1/obj0", "ab-2", "ab/obj1"]);
}
