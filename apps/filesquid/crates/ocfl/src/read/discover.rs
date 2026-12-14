//! Bounded, paged discovery of OCFL object roots in a storage root
//! (OCFL-S-004 as amended 2026-12-12, OCFL-S-001, OCFL-S-003,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decision 15).
//!
//! Discovery descends the storage hierarchy one directory level at a time and
//! stops at every directory that holds an OCFL object declaration
//! (`0=ocfl_object_*`), never listing or reading inside an object.
//! The storage root's `extensions/` directory is accepted, never searched for
//! objects, and never written; unknown files directly in the storage root are
//! ignored (OCFL 1.1 sections 4.1 and 4.4).

use std::fmt;

use super::declaration::{check_declaration, choose_declaration, too_many_declarations};
use super::error::ReadError;
use super::object::Object;
use super::small::{child, key_in};
use crate::error::OcflError;
use crate::guard::reject_git_in_root;
use crate::namaste::{Declaration, DeclarationKind, MAX_DECLARATION_ENTRIES};
use crate::storage::{
    DirEntries, StorageBackend, StorageError, MAX_DIR_ENTRIES as STORAGE_MAX_DIR_ENTRIES,
    MAX_WALK_DEPTH,
};

/// Most object roots returned in one discovery page (OCFL-S-004).
pub const MAX_OBJECT_ROOTS_PAGE: usize = 1_000;

/// Most entries (files and sub-directories) read at one directory level during
/// discovery (OCFL-S-004).
pub const MAX_DIR_ENTRIES: usize = STORAGE_MAX_DIR_ENTRIES;

/// Deepest directory level below the storage root that discovery descends
/// (OCFL-S-004; 64, matching [`MAX_WALK_DEPTH`]).
pub const MAX_DISCOVERY_DEPTH: usize = MAX_WALK_DEPTH;

/// Most object roots discovered in one storage root (OCFL-S-004). Sized for
/// the 1,000,000 entities of API-S-026 plus library objects, while leaving
/// headroom below [`MAX_DIR_ENTRIES`] for root declaration and extension
/// entries in a flat storage root.
pub const MAX_STORAGE_ROOT_OBJECTS: usize = 1_049_000;

/// Hard upper bound on stack pop iterations inside [`ObjectRootDiscovery::next_object_root`]
/// (`AGENTS.md` §22): covers `MAX_STORAGE_ROOT_OBJECTS` at maximum depth even
/// if every intermediate directory is deferred once, so no valid hierarchy
/// under any configured [`DiscoveryBounds`] can hit it.
const MAX_DISCOVERY_STEPS: usize = MAX_STORAGE_ROOT_OBJECTS
    .saturating_mul(MAX_DISCOVERY_DEPTH + 1)
    .saturating_mul(2);

/// The OCFL 1.1 object declaration file name checked on the fast path.
const OCFL_1_1_OBJECT_DECLARATION: &str = "0=ocfl_object_1.1";

/// Prefix of any OCFL object declaration file name.
const OBJECT_DECLARATION_PREFIX: &str = "0=ocfl_object_";

/// Storage-root directory reserved for OCFL storage-root extensions (OCFL 1.1
/// section 4.4).
const EXTENSIONS_DIR: &str = "extensions";

/// Forbidden Git metadata entry name (OCFL-S-001).
const GIT_ENTRY: &str = ".git";

/// Named bounds enforced during storage-root object discovery
/// (`AGENTS.md` §22, OCFL-S-004).
///
/// [`DiscoveryBounds::DEFAULT`] uses the crate's named constants. Callers MAY
/// lower bounds (for example in tests) but may never raise any bound above its
/// crate constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryBounds {
    /// Most object roots in one page (1 to [`MAX_OBJECT_ROOTS_PAGE`]).
    pub max_page: usize,
    /// Most entries in one directory level (1 to [`MAX_DIR_ENTRIES`]).
    pub max_dir_entries: usize,
    /// Deepest directory level below the storage root (1 to
    /// [`MAX_DISCOVERY_DEPTH`]).
    pub max_depth: usize,
    /// Most object roots in one storage root (1 to
    /// [`MAX_STORAGE_ROOT_OBJECTS`]).
    pub max_objects: usize,
}

impl DiscoveryBounds {
    /// Default engine bounds using every named crate constant.
    pub const DEFAULT: Self = Self {
        max_page: MAX_OBJECT_ROOTS_PAGE,
        max_dir_entries: MAX_DIR_ENTRIES,
        max_depth: MAX_DISCOVERY_DEPTH,
        max_objects: MAX_STORAGE_ROOT_OBJECTS,
    };

    /// Validate that every bound is at least 1 and no greater than its crate
    /// constant.
    pub(crate) fn validate(&self) -> Result<(), ReadError> {
        check_bound(
            "object roots per page",
            self.max_page,
            MAX_OBJECT_ROOTS_PAGE,
        )?;
        check_bound(
            "entries in one directory level",
            self.max_dir_entries,
            MAX_DIR_ENTRIES,
        )?;
        check_bound(
            "storage hierarchy depth",
            self.max_depth,
            MAX_DISCOVERY_DEPTH,
        )?;
        check_bound(
            "object roots in one storage root",
            self.max_objects,
            MAX_STORAGE_ROOT_OBJECTS,
        )?;
        Ok(())
    }
}

impl Default for DiscoveryBounds {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One page of discovered object roots, in lexical byte order (OCFL-S-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectRootsPage {
    /// Object roots on this page, as key prefixes without a trailing `/`, in
    /// lexical byte order.
    pub roots: Vec<String>,
    /// Pass this as `start_after` to fetch the next page; `None` only when
    /// the whole storage root has been discovered.
    pub next: Option<String>,
}

/// One pending directory inside a parent directory frame.
#[derive(Debug, Clone)]
struct PendingDir {
    name: String,
    known_intermediate: bool,
}

/// One directory level on the discovery stack. `pending` is stored in reverse
/// lexical order so `pop()` returns the smallest remaining directory in O(1).
#[derive(Debug, Clone)]
struct DirFrame {
    prefix: String,
    depth: usize,
    pending: Vec<PendingDir>,
}

/// Pull-based, paged object-root discovery over one opened storage root
/// (OCFL-S-004). Holds at most one page of object roots in memory plus the
/// active hierarchy stack (at most [`MAX_DISCOVERY_DEPTH`] frames).
pub struct ObjectRootDiscovery<'a, B: StorageBackend> {
    backend: &'a B,
    declaration: Declaration,
    bounds: DiscoveryBounds,
    root_dirs: Vec<String>,
    stack: Vec<DirFrame>,
    total_discovered: usize,
    last_root: Option<String>,
    done: bool,
}

impl<'a, B: StorageBackend> ObjectRootDiscovery<'a, B> {
    /// Validate the storage root's declaration and root-level guards once,
    /// without reading inside any object, and prepare paged discovery.
    pub(crate) async fn open(backend: &'a B, bounds: DiscoveryBounds) -> Result<Self, ReadError> {
        bounds.validate()?;
        backend
            .check_hierarchy_level("", bounds.max_dir_entries)
            .await?;
        let entries = backend.list_dir("", bounds.max_dir_entries).await?;
        reject_git_entry("", &entries)?;
        let declaration = verify_root_declarations(backend, &entries.files).await?;
        let root_dirs: Vec<String> = entries
            .dirs
            .into_iter()
            .filter(|d| d != EXTENSIONS_DIR)
            .collect();
        let stack = initial_stack(&root_dirs);
        let done = stack.is_empty();
        Ok(Self {
            backend,
            declaration,
            bounds,
            root_dirs,
            stack,
            total_discovered: 0,
            last_root: None,
            done,
        })
    }

    /// The storage root's conformance declaration.
    pub fn declaration(&self) -> Declaration {
        self.declaration
    }

    /// Open the object whose root is `root`.
    ///
    /// # Errors
    ///
    /// As [`Object::open`].
    pub async fn open_object(&self, root: &str) -> Result<Object<'a, B>, ReadError> {
        Object::open(self.backend, root).await
    }

    /// Discover the next page of object roots strictly after `start_after`
    /// (`None` for the first page), in lexical byte order.
    ///
    /// Sequential calls passing the previous page's [`ObjectRootsPage::next`]
    /// continue in O(N) total work across the storage root. When a bound is
    /// hit, this page returns `Err(ReadError::Storage(StorageError::LimitExceeded))`
    /// naming the bound, and never answers a partial storage root as complete.
    ///
    /// # Errors
    ///
    /// [`ReadError::Guard`] for `.git` above an object root or in an object
    /// root; [`ReadError::Storage`] for a link, empty directory above object
    /// roots, a bound exceeded, or a backend failure.
    pub async fn next_page(
        &mut self,
        start_after: Option<&str>,
    ) -> Result<ObjectRootsPage, ReadError> {
        if start_after != self.last_root.as_deref() {
            self.seek_after(start_after).await?;
        }
        if self.done {
            return Ok(ObjectRootsPage {
                roots: Vec::new(),
                next: None,
            });
        }
        let mut roots = Vec::with_capacity(self.bounds.max_page);
        for _ in 0..self.bounds.max_page {
            let Some(root) = self.next_object_root().await? else {
                self.done = true;
                break;
            };
            self.count_discovered()?;
            roots.push(root);
        }
        self.prune_empty_frames();
        if !self.done && self.stack.is_empty() {
            self.done = true;
        }
        let next = if self.done {
            None
        } else {
            roots.last().cloned()
        };
        self.last_root = next.clone();
        Ok(ObjectRootsPage { roots, next })
    }

    /// Pop any exhausted directory frames from the top of `self.stack` so an
    /// exhausted traversal reports `next: None` without an extra empty page.
    fn prune_empty_frames(&mut self) {
        let cap = self.bounds.max_depth.saturating_add(2);
        for _ in 0..cap {
            if self.stack.last().is_some_and(|f| f.pending.is_empty()) {
                self.stack.pop();
            } else {
                break;
            }
        }
    }

    /// Reset the cursor and advance past every object root `<= start_after`,
    /// counting them toward `bounds.max_objects`.
    async fn seek_after(&mut self, start_after: Option<&str>) -> Result<(), ReadError> {
        self.stack = initial_stack(&self.root_dirs);
        self.total_discovered = 0;
        self.last_root = start_after.map(str::to_string);
        self.done = self.stack.is_empty();
        let Some(target) = start_after else {
            return Ok(());
        };
        let step_cap = self.bounds.max_objects.saturating_add(1);
        for _ in 0..step_cap {
            let Some(found) = self.next_object_root().await? else {
                self.done = true;
                return Ok(());
            };
            self.count_discovered()?;
            if found.as_str() > target {
                // Put this root back by decrementing count and pushing it as a
                // single-entry frame so `next_page` emits it first.
                self.total_discovered -= 1;
                self.stack.push(DirFrame {
                    prefix: String::new(),
                    depth: 0,
                    pending: vec![PendingDir {
                        name: found,
                        known_intermediate: false,
                    }],
                });
                return Ok(());
            }
        }
        Err(limit_error(
            "object roots in one storage root",
            self.bounds.max_objects,
        ))
    }

    /// Increment `total_discovered` and fail if it exceeds `bounds.max_objects`.
    fn count_discovered(&mut self) -> Result<(), ReadError> {
        self.total_discovered = self.total_discovered.saturating_add(1);
        if self.total_discovered > self.bounds.max_objects {
            return Err(limit_error(
                "object roots in one storage root",
                self.bounds.max_objects,
            ));
        }
        Ok(())
    }

    /// Advance the stack until the next object root is found, or `None` when
    /// every hierarchy directory has been visited.
    async fn next_object_root(&mut self) -> Result<Option<String>, ReadError> {
        for _ in 0..MAX_DISCOVERY_STEPS {
            let Some(frame) = self.stack.last_mut() else {
                return Ok(None);
            };
            let Some(item) = frame.pending.pop() else {
                self.stack.pop();
                continue;
            };
            let dir = child(&frame.prefix, &item.name);
            let depth = frame.depth + 1;
            if depth > self.bounds.max_depth {
                return Err(limit_error(
                    "storage hierarchy depth",
                    self.bounds.max_depth,
                ));
            }
            if !item.known_intermediate && self.is_ocfl_1_1_object(&dir).await? {
                reject_git_in_root(self.backend, &dir).await?;
                return Ok(Some(dir));
            }
            if let Some(object_root) = self.inspect_non_1_1_dir(item, dir, depth).await? {
                return Ok(Some(object_root));
            }
        }
        Err(limit_error(
            "object roots in one storage root",
            self.bounds.max_objects,
        ))
    }

    /// Fast path: check whether `dir` directly holds `0=ocfl_object_1.1`
    /// without listing `dir` or anything inside it.
    async fn is_ocfl_1_1_object(&self, dir: &str) -> Result<bool, ReadError> {
        let key = key_in(dir, OCFL_1_1_OBJECT_DECLARATION)?;
        Ok(self.backend.exists(&key).await?)
    }

    /// Slow path for a directory without `0=ocfl_object_1.1`: run hierarchy
    /// and Git guards on its level, detect any other `0=ocfl_object_*`
    /// declaration, or descend into its sub-directories in exact lexical order.
    async fn inspect_non_1_1_dir(
        &mut self,
        item: PendingDir,
        dir: String,
        depth: usize,
    ) -> Result<Option<String>, ReadError> {
        self.backend
            .check_hierarchy_level(&dir, self.bounds.max_dir_entries)
            .await?;
        let entries = self
            .backend
            .list_dir(&dir, self.bounds.max_dir_entries)
            .await?;
        reject_git_entry(&dir, &entries)?;
        if entries
            .files
            .iter()
            .any(|f| f.starts_with(OBJECT_DECLARATION_PREFIX))
        {
            return Ok(Some(dir));
        }
        if !item.known_intermediate && defer_if_prefix_sibling(self.stack.last_mut(), item.name) {
            return Ok(None);
        }
        if entries.dirs.is_empty() {
            return Ok(None);
        }
        if depth + 1 > self.bounds.max_depth {
            return Err(limit_error(
                "storage hierarchy depth",
                self.bounds.max_depth,
            ));
        }
        self.stack.push(frame_from_dirs(dir, depth, &entries.dirs));
        Ok(None)
    }
}

impl<B: StorageBackend> fmt::Debug for ObjectRootDiscovery<'_, B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObjectRootDiscovery")
            .field("declaration", &self.declaration)
            .field("bounds", &self.bounds)
            .field("total_discovered", &self.total_discovered)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}

/// Build the initial single-frame stack from the storage root's immediate
/// sub-directories (excluding `extensions`).
fn initial_stack(root_dirs: &[String]) -> Vec<DirFrame> {
    if root_dirs.is_empty() {
        return Vec::new();
    }
    vec![frame_from_dirs(String::new(), 0, root_dirs)]
}

/// Build a directory frame whose `pending` stack pops in ascending lexical
/// order.
fn frame_from_dirs(prefix: String, depth: usize, sorted_dirs: &[String]) -> DirFrame {
    let pending = sorted_dirs
        .iter()
        .rev()
        .map(|name| PendingDir {
            name: name.clone(),
            known_intermediate: false,
        })
        .collect();
    DirFrame {
        prefix,
        depth,
        pending,
    }
}

/// Defer an intermediate directory `name` behind any sibling that starts with
/// `name` followed by a byte `< '/'` (such as `'-'` or `'.'`), preserving exact
/// lexical byte order of full paths (`"ab-2" < "ab/obj1"`). Returns `true` if
/// `name` was deferred.
fn defer_if_prefix_sibling(frame: Option<&mut DirFrame>, name: String) -> bool {
    let Some(frame) = frame else {
        return false;
    };
    let mut idx = frame.pending.len();
    while idx > 0 && precedes_dir_slash(&frame.pending[idx - 1].name, &name) {
        idx -= 1;
    }
    if idx == frame.pending.len() {
        return false;
    }
    frame.pending.insert(
        idx,
        PendingDir {
            name,
            known_intermediate: true,
        },
    );
    true
}

/// Whether `sibling` sorts strictly before `format!("{dir}/")` in lexical byte
/// order because `sibling` starts with `dir` followed by a byte `< '/'`.
fn precedes_dir_slash(sibling: &str, dir: &str) -> bool {
    sibling.as_bytes().starts_with(dir.as_bytes())
        && sibling
            .as_bytes()
            .get(dir.len())
            .is_some_and(|&byte| byte < b'/')
}

/// Check the storage root's `0=` declaration files and refuse an object
/// declared at the storage root itself. Unknown files are ignored (OCFL 1.1
/// section 4.1).
async fn verify_root_declarations<B: StorageBackend>(
    backend: &B,
    root_files: &[String],
) -> Result<Declaration, ReadError> {
    let kind = DeclarationKind::StorageRoot;
    let mut names = Vec::new();
    let mut count = 0usize;
    let mut has_object_decl = false;
    for file in root_files {
        if file.starts_with(OBJECT_DECLARATION_PREFIX) {
            has_object_decl = true;
        }
        if file.starts_with("0=") {
            count = count.saturating_add(1);
            if names.len() < MAX_DECLARATION_ENTRIES {
                names.push(file.as_str());
            }
        }
    }
    if count > MAX_DECLARATION_ENTRIES {
        return Err(too_many_declarations("", kind, count));
    }
    let declaration = choose_declaration("", kind, names.into_iter())?;
    check_declaration(backend, "", &declaration).await?;
    if has_object_decl {
        return Err(ReadError::ObjectAtStorageRoot);
    }
    Ok(declaration)
}

/// Refuse a `.git` file or directory directly inside `dir` (OCFL-S-001).
fn reject_git_entry(dir: &str, entries: &DirEntries) -> Result<(), ReadError> {
    let has_git = entries.files.binary_search(&GIT_ENTRY.to_string()).is_ok()
        || entries.dirs.binary_search(&GIT_ENTRY.to_string()).is_ok();
    if has_git {
        return Err(ReadError::Guard(OcflError::GitDirectoryForbidden {
            root: dir.to_string(),
        }));
    }
    Ok(())
}

/// Validate one bound value against `1..=max`.
fn check_bound(what: &'static str, value: usize, max: usize) -> Result<(), ReadError> {
    if value == 0 {
        return Err(StorageError::InvalidArgument {
            reason: format!("{what} must be at least 1"),
        }
        .into());
    }
    if value > max {
        return Err(limit_error(what, max));
    }
    Ok(())
}

/// Build a [`ReadError::Storage`] with [`StorageError::LimitExceeded`].
fn limit_error(what: &'static str, limit: usize) -> ReadError {
    StorageError::LimitExceeded {
        what,
        limit: limit as u64,
    }
    .into()
}
