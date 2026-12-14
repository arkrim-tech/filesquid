//! Opening an OCFL storage root and discovering its objects (OCFL 1.1
//! section 4; ADR 023 Decision 2; ADR 042 Decision 15).

use std::fmt;

use super::discover::{DiscoveryBounds, ObjectRootDiscovery, ObjectRootsPage};
use super::error::ReadError;
use super::object::Object;
use crate::namaste::Declaration;
use crate::storage::{StorageBackend, StorageError};

/// One opened storage root: its declaration and the object roots found in
/// it when it was opened.
pub struct StorageRoot<'a, B: StorageBackend> {
    backend: &'a B,
    declaration: Declaration,
    objects: Vec<String>,
}

impl<'a, B: StorageBackend> StorageRoot<'a, B> {
    /// Open the storage root at the root of `backend` and discover every
    /// object root without reading inside any object (OCFL-S-004).
    ///
    /// Descends one directory level at a time using [`DiscoveryBounds::DEFAULT`],
    /// stopping at directories that hold an object declaration, skipping
    /// `extensions/` (OCFL 1.1 section 4.4) and ignoring unknown files directly
    /// in the storage root (section 4.1). Runs the Git and hierarchy guards on
    /// every visited directory above the object roots (OCFL-S-001).
    ///
    /// Fails as a whole with no partial list if any bound is exceeded. For
    /// page-by-page discovery that holds at most one page in memory, use
    /// [`discover`](Self::discover) or
    /// [`discover_objects_page`](Self::discover_objects_page).
    ///
    /// # Errors
    ///
    /// [`ReadError::Format`] with E069 or E080 for the declaration;
    /// [`ReadError::UnsupportedVersion`] for a storage root that is not
    /// OCFL 1.1; [`ReadError::Guard`] for forbidden Git metadata;
    /// [`ReadError::ObjectAtStorageRoot`] when the storage root also declares
    /// an object; [`ReadError::Storage`] for a link, an empty directory above
    /// object roots, a bound exceeded or a backend error.
    pub async fn open(backend: &'a B) -> Result<Self, ReadError> {
        Self::open_with_bounds(backend, DiscoveryBounds::DEFAULT).await
    }

    /// Open the storage root and discover every object root under custom
    /// (lowered) [`DiscoveryBounds`]. Fails as a whole with no partial list
    /// when any bound is hit.
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open).
    pub async fn open_with_bounds(
        backend: &'a B,
        bounds: DiscoveryBounds,
    ) -> Result<Self, ReadError> {
        let mut discovery = Self::discover_with_bounds(backend, bounds).await?;
        let declaration = discovery.declaration();
        let mut objects = Vec::new();
        let mut after: Option<String> = None;
        let max_pages = bounds
            .max_objects
            .div_ceil(bounds.max_page)
            .saturating_add(2);
        for _ in 0..max_pages {
            let page = discovery.next_page(after.as_deref()).await?;
            objects.extend(page.roots);
            match page.next {
                Some(next) => after = Some(next),
                None => {
                    tracing::debug!(objects = objects.len(), "opened OCFL storage root");
                    return Ok(Self {
                        backend,
                        declaration,
                        objects,
                    });
                }
            }
        }
        Err(StorageError::LimitExceeded {
            what: "object roots in one storage root",
            limit: bounds.max_objects as u64,
        }
        .into())
    }

    /// Open the storage root for paged object-root discovery under
    /// [`DiscoveryBounds::DEFAULT`], holding at most one page in memory
    /// (OCFL-S-004).
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open) for the storage-root declaration and root-level
    /// guards.
    pub async fn discover(backend: &'a B) -> Result<ObjectRootDiscovery<'a, B>, ReadError> {
        Self::discover_with_bounds(backend, DiscoveryBounds::DEFAULT).await
    }

    /// Open the storage root for paged object-root discovery under custom
    /// (lowered) [`DiscoveryBounds`].
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open) for the storage-root declaration, root-level
    /// guards, and bound validation.
    pub async fn discover_with_bounds(
        backend: &'a B,
        bounds: DiscoveryBounds,
    ) -> Result<ObjectRootDiscovery<'a, B>, ReadError> {
        ObjectRootDiscovery::open(backend, bounds).await
    }

    /// Stateless convenience call: discover one page of at most `limit` object
    /// roots strictly after `start_after` (`None` for the first page), under
    /// [`DiscoveryBounds::DEFAULT`].
    ///
    /// For multi-page scans of large storage roots, prefer
    /// [`discover`](Self::discover) so sequential pages run in O(N) total work.
    ///
    /// # Errors
    ///
    /// As [`ObjectRootDiscovery::next_page`].
    pub async fn discover_objects_page(
        backend: &B,
        start_after: Option<&str>,
        limit: usize,
    ) -> Result<ObjectRootsPage, ReadError> {
        let bounds = DiscoveryBounds {
            max_page: limit,
            ..DiscoveryBounds::DEFAULT
        };
        Self::discover_objects_page_with_bounds(backend, start_after, bounds).await
    }

    /// Stateless convenience call: discover one page of object roots strictly
    /// after `start_after` under custom [`DiscoveryBounds`].
    ///
    /// # Errors
    ///
    /// As [`ObjectRootDiscovery::next_page`].
    pub async fn discover_objects_page_with_bounds(
        backend: &B,
        start_after: Option<&str>,
        bounds: DiscoveryBounds,
    ) -> Result<ObjectRootsPage, ReadError> {
        let mut discovery = ObjectRootDiscovery::open(backend, bounds).await?;
        discovery.next_page(start_after).await
    }

    /// The storage root's conformance declaration.
    pub fn declaration(&self) -> Declaration {
        self.declaration
    }

    /// The object roots discovered when the storage root was opened, as key
    /// prefixes in lexical order.
    pub fn objects(&self) -> &[String] {
        &self.objects
    }

    /// Open the object whose root is `root` (one of [`objects`](Self::objects)
    /// or any other object root in this storage root).
    ///
    /// # Errors
    ///
    /// As [`Object::open`].
    pub async fn open_object(&self, root: &str) -> Result<Object<'a, B>, ReadError> {
        Object::open(self.backend, root).await
    }
}

impl<B: StorageBackend> fmt::Debug for StorageRoot<'_, B> {
    /// Show the storage root; the backend need not implement `Debug`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StorageRoot")
            .field("declaration", &self.declaration)
            .field("objects", &self.objects)
            .finish_non_exhaustive()
    }
}
