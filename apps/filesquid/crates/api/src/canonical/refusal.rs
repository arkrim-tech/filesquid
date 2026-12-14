//! The refusals of the aggregate layout and their journal entries (API-S-039).
//!
//! A refusal is decided before anything is staged, carries a fixed code and is journaled
//! exactly once, through the journal the caller hands in ([`RefusalJournal`]): the profile
//! has no journal of its own. Entries carry opaque identifiers only, never a title or a path.

use super::hierarchy::{EntryKind, LibraryIndex};
use super::CanonicalError;
use crate::journal::{JournalEntry, Level, Outcome};

/// Journal operation of a snapshot rebuild that found the snapshot and the objects apart.
pub const REBUILD_OPERATION: &str = "library.snapshot.rebuild";

/// Error code of the journal entry of such a rebuild.
pub const SNAPSHOT_DISAGREED: &str = "snapshot_disagreed";

/// Journal operation when a shard exceeds its size bound and the manifest becomes `stale`.
pub const STALE_OPERATION: &str = "library.snapshot.stale";

/// Error code of the journal entry when a shard exceeds its size bound.
pub const SNAPSHOT_STALE: &str = "snapshot_shard_bound_exceeded";

/// What the owner is told about a library in the earlier layout.
pub const LAYOUT_MESSAGE: &str =
    "This library was made by a development build of FileSquid and has to be created again.";

/// Why a parent link is refused. Each is answered as `invalid_request` with its fixed code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentRefusal {
    /// The parent names a missing aggregate.
    NotFound,
    /// The parent is an aggregate of another library, a `library` or `virtual-collection`
    /// aggregate, the object itself, or a parent the child's type may not have.
    NotAllowed,
    /// The change would make a cycle.
    Cycle,
    /// The change would make a chain of more than 16 parents.
    TooDeep,
}

impl ParentRefusal {
    /// The refusal's fixed code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "parent_not_found",
            Self::NotAllowed => "parent_not_allowed",
            Self::Cycle => "parent_cycle",
            Self::TooDeep => "parent_too_deep",
        }
    }
}

/// A failure of a write or a read of the aggregate layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// The parent link is refused; nothing was staged.
    Parent(ParentRefusal),
    /// A request tried to write an aggregate of the reserved type `library`, or to change
    /// an aggregate's type; nothing was staged.
    TypeReserved,
    /// The library already holds its maximum number of entities; nothing was staged.
    EntityLimit,
    /// The storage root already holds its library aggregate; nothing was staged.
    LibraryExists,
    /// The storage root holds an OCFL object at `snapshot/`, written by a development build.
    /// It is left unchanged and never read, converted or repaired.
    LayoutUnsupported,
    /// Permanent deletion of a deleted aggregate was refused because a live (unexpired,
    /// non-permanently-deleted) file or aggregate still names it as parent.
    AggregateNotEmpty,
    /// The record is not one the `metadata` codec accepts, or another writer changed the
    /// same record first; the detail is a fixed code, never a stored value.
    Record(&'static str),
    /// The storage root holds aggregates and no library aggregate, or more than one.
    LibraryAggregate(&'static str),
    /// A canonical read or commit failed.
    Canonical(CanonicalError),
}

impl ProfileError {
    /// The API error kind this failure is answered as.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Parent(_) | Self::TypeReserved | Self::EntityLimit => "invalid_request",
            Self::LibraryExists | Self::LayoutUnsupported | Self::AggregateNotEmpty => "conflict",
            Self::Record("conflict") | Self::Canonical(CanonicalError::Conflict) => "conflict",
            Self::Canonical(CanonicalError::Unavailable(_)) => "unavailable",
            Self::Record(_) => "invalid_request",
            Self::LibraryAggregate(_) | Self::Canonical(_) => "internal",
        }
    }

    /// The failure's fixed code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Parent(refusal) => refusal.code(),
            Self::TypeReserved => "aggregate_type_reserved",
            Self::EntityLimit => "library_entity_limit",
            Self::LibraryExists => "library_exists",
            Self::LayoutUnsupported => "library_layout_unsupported",
            Self::AggregateNotEmpty => "aggregate_not_empty",
            Self::Record(code) | Self::LibraryAggregate(code) => code,
            Self::Canonical(error) => error.code(),
        }
    }

    /// What a person is told. It names no path, title or identifier.
    pub fn message(&self) -> &'static str {
        match self {
            Self::Parent(ParentRefusal::NotFound) => "The destination does not exist.",
            Self::Parent(ParentRefusal::NotAllowed) => "That destination cannot hold this item.",
            Self::Parent(ParentRefusal::Cycle) => "An item cannot be moved into itself.",
            Self::Parent(ParentRefusal::TooDeep) => "That destination is nested too deeply.",
            Self::TypeReserved => "A library is made only when it is created.",
            Self::EntityLimit => "This library has reached the limit of items it can hold.",
            Self::LibraryExists => "This folder already holds a library.",
            Self::LayoutUnsupported => LAYOUT_MESSAGE,
            Self::AggregateNotEmpty => {
                "This folder or collection still has items in it and cannot be permanently deleted."
            }
            Self::Record("conflict") | Self::Canonical(CanonicalError::Conflict) => {
                "Something else changed this item first. Nothing was changed."
            }
            Self::Canonical(CanonicalError::Unavailable(_)) => {
                "The library's storage is not available now."
            }
            Self::Record(_) => "The record was refused.",
            Self::LibraryAggregate(_) => "The library could not be read.",
            Self::Canonical(_) => "The operation failed.",
        }
    }
}

impl From<CanonicalError> for ProfileError {
    /// A canonical failure, kept with its own code.
    fn from(error: CanonicalError) -> Self {
        Self::Canonical(error)
    }
}

/// Where the profile's refusals are journaled. The host hands in its journal; the entry is
/// recorded before the refusal is answered.
pub trait RefusalJournal: Send + Sync {
    /// Record `entry` in the activity journal.
    fn record(&self, entry: JournalEntry);
}

/// The command a write belongs to, as its journal entries name it.
#[derive(Clone, Copy, Debug)]
pub struct Attempt<'a> {
    /// The dotted journal operation name of the command.
    pub operation: &'a str,
    /// The operation ID shared by every version and journal entry of the command.
    pub operation_id: &'a str,
    /// The journal actor: `system` or an opaque principal name.
    pub actor: &'a str,
}

/// What a write of the profile is checked and journaled with.
#[derive(Clone, Copy)]
pub struct Guard<'a> {
    /// The command.
    pub attempt: Attempt<'a>,
    /// The journal a refusal is recorded in.
    pub journal: &'a dyn RefusalJournal,
    /// Whether an identifier this library does not hold names an aggregate of another
    /// library the host knows.
    pub elsewhere: &'a (dyn Fn(&str) -> bool + Send + Sync),
}

impl<'a> Guard<'a> {
    /// Check that the object `child_id` of `kind` may name `parent`, before anything is
    /// staged. A refusal is journaled once, then answered. Calls the journal.
    ///
    /// # Errors
    /// [`ProfileError::Parent`] with the refusal of [`LibraryIndex::check_parent`].
    pub fn checked_parent(
        &self,
        index: &LibraryIndex,
        child_id: &str,
        kind: &EntryKind,
        parent: Option<&str>,
    ) -> Result<(), ProfileError> {
        index
            .check_parent(child_id, kind, parent, self.elsewhere)
            .map_err(|refusal| self.refuse(ProfileError::Parent(refusal), &[child_id]))
    }

    /// Journal the refusal `error` of this command once, naming `targets`, and hand it back.
    /// Calls the journal.
    pub fn refuse(&self, error: ProfileError, targets: &[&str]) -> ProfileError {
        let entry = self.entry(Outcome::Failed, error.code(), targets);
        self.journal.record(entry);
        error
    }

    /// Journal once that a rebuild found the snapshot and the objects apart and rebuilt the
    /// snapshot from the objects. Calls the journal.
    pub fn record_rebuild(&self, library_id: &str) {
        let entry = JournalEntry::new(REBUILD_OPERATION, Outcome::Succeeded)
            .level(Level::Warn)
            .actor(self.attempt.actor)
            .operation_id(self.attempt.operation_id)
            .error_code(SNAPSHOT_DISAGREED)
            .target(library_id);
        self.journal.record(entry.redacted());
    }

    /// Journal once that a shard would exceed its bound and the snapshot manifest was marked
    /// `stale` without refusing the command. Calls the journal.
    pub fn record_stale(&self, library_id: &str) {
        let entry = JournalEntry::new(STALE_OPERATION, Outcome::Succeeded)
            .level(Level::Warn)
            .actor(self.attempt.actor)
            .operation_id(self.attempt.operation_id)
            .error_code(SNAPSHOT_STALE)
            .target(library_id);
        self.journal.record(entry.redacted());
    }

    /// The journal entry of this command with `outcome` and `code`, naming `targets`. Pure.
    fn entry(&self, outcome: Outcome, code: &str, targets: &[&str]) -> JournalEntry {
        let entry = JournalEntry::new(self.attempt.operation, outcome)
            .actor(self.attempt.actor)
            .operation_id(self.attempt.operation_id)
            .error_code(code);
        targets
            .iter()
            .fold(entry, |entry, target| entry.target(*target))
            .redacted()
    }
}
