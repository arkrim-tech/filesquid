//! The state a file or an aggregate keeps in its own record (MD-S-015;
//! [ADR 042](../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 3 and 8): its parent link, its hidden flag, its own deleted
//! state and its listing order key.
//!
//! [`ItemState`] is pure data and checks its shape only. Whether the parent
//! exists, is of an allowed type or would make a cycle is the caller's check
//! (API-S-039). In a record the state is five header lines, one JSON value
//! each:
//!
//! ```text
//! parent_id: "7b0c2f8e-1111-4222-8333-444455556666"
//! hidden: false
//! deleted_at: null
//! purge_after: null
//! order: "V"
//! ```
//!
//! A non-empty `parent_id` also reads as the statement `dcterms:isPartOf`
//! with the value `urn:uuid:<parent-id>` ([`ItemState::is_part_of`]); the
//! records write that statement themselves and refuse a text in which the
//! two disagree.
//!
//! The order key is 1 to 64 bytes of `[0-9A-Za-z]`, compared bytewise.
//! [`order_key_between`] chooses a key between two neighbours, so placing
//! one item writes that item's record only, and [`compare_siblings`] is the
//! listing order: placed items by key, then by name, then by identifier.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::import::time::{cmp_rfc3339_utc, is_rfc3339_utc};

/// Longest listing order key, in bytes.
pub const MAX_ORDER_KEY_BYTES: usize = 64;

/// What comes before a parent identifier in `dcterms:isPartOf`.
pub const PARENT_URN_PREFIX: &str = "urn:uuid:";

/// The digits of an order key in bytewise order: `0-9`, `A-Z`, `a-z`.
const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// One more than the largest digit value: the upper bound of a key with no
/// right neighbour.
const BASE: usize = DIGITS.len();

/// The header keys of the item state, in the order they are written.
pub(crate) const ITEM_KEYS: [&str; 5] =
    ["parent_id", "hidden", "deleted_at", "purge_after", "order"];

/// Why an item state was refused. Messages carry no stored value.
#[derive(Debug, Error, PartialEq, Eq, Clone, Copy)]
pub enum ItemError {
    /// The parent identifier is not a UUID v4.
    #[error("the parent identifier must be a UUID v4 or empty")]
    InvalidParentId,
    /// Only one of `deleted_at` and `purge_after` is present.
    #[error("`deleted_at` and `purge_after` must both be present or both be absent")]
    DeletedStateIncomplete,
    /// `deleted_at` is not an RFC 3339 UTC time.
    #[error("`deleted_at` must be an RFC 3339 UTC time")]
    InvalidDeletedAt,
    /// `purge_after` is not an RFC 3339 UTC time.
    #[error("`purge_after` must be an RFC 3339 UTC time")]
    InvalidPurgeAfter,
    /// `purge_after` is earlier than `deleted_at`: the item could be purged
    /// before it was deleted.
    #[error("`purge_after` must not be earlier than `deleted_at`")]
    PurgeBeforeDeletion,
    /// The order key is not 1 to 64 bytes of `[0-9A-Za-z]`.
    #[error("the order key must be 1 to 64 bytes of digits and ASCII letters")]
    InvalidOrderKey,
    /// `parent_id` and `dcterms:isPartOf` name different parents, or only
    /// one of them names one.
    #[error("`parent_id` and `dcterms:isPartOf` disagree")]
    ParentLinkDisagrees,
    /// The left neighbour's key is not below the right neighbour's.
    #[error("the left neighbour's order key must sort before the right neighbour's")]
    NeighboursOutOfOrder,
    /// No key of at most 64 bytes sorts between the two neighbours.
    #[error("no order key fits between the two neighbours")]
    NoRoomBetween,
}

/// An item's own deleted state: when it was deleted and when it may be
/// purged, both RFC 3339 UTC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deleted {
    /// When the item itself was deleted.
    pub deleted_at: String,
    /// The time after which the expiry job may purge it.
    pub purge_after: String,
}

/// The parent link, hidden flag, deleted state and order key of one item.
/// The default is a shown, undeleted, unplaced item at the top of the
/// hierarchy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemState {
    /// The parent aggregate; `None` at the top of the hierarchy.
    parent_id: Option<String>,
    /// Whether the item is hidden.
    hidden: bool,
    /// The item's own deleted state.
    deleted: Option<Deleted>,
    /// The listing order key.
    order_key: Option<String>,
}

impl ItemState {
    /// The parent aggregate's identifier; `None` at the top of the hierarchy.
    pub fn parent_id(&self) -> Option<&str> {
        self.parent_id.as_deref()
    }

    /// Set the parent link, or clear it with `None`. A move is this change.
    ///
    /// # Errors
    ///
    /// [`ItemError::InvalidParentId`] for a value that is not a UUID v4;
    /// nothing changes.
    pub fn set_parent_id(&mut self, parent_id: Option<&str>) -> Result<(), ItemError> {
        if parent_id.is_some_and(|id| !is_uuid_v4(id)) {
            return Err(ItemError::InvalidParentId);
        }
        self.parent_id = parent_id.map(str::to_string);
        Ok(())
    }

    /// The parent link as the value of `dcterms:isPartOf`:
    /// `urn:uuid:<parent-id>`, or `None` without a parent.
    pub fn is_part_of(&self) -> Option<String> {
        self.parent_id
            .as_ref()
            .map(|id| format!("{PARENT_URN_PREFIX}{id}"))
    }

    /// Whether the item is hidden.
    pub fn hidden(&self) -> bool {
        self.hidden
    }

    /// Hide or show the item.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// The item's own deleted state, when it was itself deleted.
    pub fn deleted(&self) -> Option<&Deleted> {
        self.deleted.as_ref()
    }

    /// Mark the item deleted at `deleted_at`, to be purged after
    /// `purge_after`.
    ///
    /// # Errors
    ///
    /// [`ItemError::InvalidDeletedAt`] or [`ItemError::InvalidPurgeAfter`]
    /// for a value that is not an RFC 3339 UTC time;
    /// [`ItemError::PurgeBeforeDeletion`] when `purge_after` is earlier
    /// than `deleted_at`. Nothing changes.
    pub fn set_deleted(&mut self, deleted_at: &str, purge_after: &str) -> Result<(), ItemError> {
        let deleted = Deleted {
            deleted_at: deleted_at.to_string(),
            purge_after: purge_after.to_string(),
        };
        check_deleted(&deleted)?;
        self.deleted = Some(deleted);
        Ok(())
    }

    /// Clear the item's own deleted state: a restore.
    pub fn clear_deleted(&mut self) {
        self.deleted = None;
    }

    /// The listing order key; `None` for an item that was never placed.
    pub fn order_key(&self) -> Option<&str> {
        self.order_key.as_deref()
    }

    /// Set the listing order key, or clear it with `None`.
    ///
    /// # Errors
    ///
    /// [`ItemError::InvalidOrderKey`]; nothing changes.
    pub fn set_order_key(&mut self, order_key: Option<&str>) -> Result<(), ItemError> {
        if order_key.is_some_and(|key| !is_order_key(key)) {
            return Err(ItemError::InvalidOrderKey);
        }
        self.order_key = order_key.map(str::to_string);
        Ok(())
    }

    /// Check the state's shape: the parent identifier, the two deleted
    /// times and their order, and the order key.
    ///
    /// # Errors
    ///
    /// The first rule that fails, as an [`ItemError`].
    pub fn validate(&self) -> Result<(), ItemError> {
        if self.parent_id.as_deref().is_some_and(|id| !is_uuid_v4(id)) {
            return Err(ItemError::InvalidParentId);
        }
        if let Some(deleted) = &self.deleted {
            check_deleted(deleted)?;
        }
        if self.order_key.as_deref().is_some_and(|k| !is_order_key(k)) {
            return Err(ItemError::InvalidOrderKey);
        }
        Ok(())
    }

    /// Check that `statement`, the record's `dcterms:isPartOf` value if it
    /// has one, names the same parent as `parent_id`.
    ///
    /// # Errors
    ///
    /// [`ItemError::ParentLinkDisagrees`].
    pub(crate) fn check_is_part_of(&self, statement: Option<&str>) -> Result<(), ItemError> {
        if statement == self.is_part_of().as_deref() {
            return Ok(());
        }
        Err(ItemError::ParentLinkDisagrees)
    }

    /// The five header lines, each `key: <json>` and a line feed.
    pub(crate) fn header_lines(&self) -> String {
        let wire = Wire {
            parent_id: self.parent_id.clone().unwrap_or_default(),
            hidden: self.hidden,
            deleted_at: self.deleted.as_ref().map(|d| d.deleted_at.clone()),
            purge_after: self.deleted.as_ref().map(|d| d.purge_after.clone()),
            order: self.order_key.clone(),
        };
        let values = [
            json(&wire.parent_id),
            json(&wire.hidden),
            json(&wire.deleted_at),
            json(&wire.purge_after),
            json(&wire.order),
        ];
        let mut out = String::new();
        for (key, value) in ITEM_KEYS.iter().zip(values) {
            out.push_str(key);
            out.push_str(": ");
            out.push_str(&value);
            out.push('\n');
        }
        out
    }

    /// Read the state from the JSON values of its five header lines, given
    /// in the order of [`ITEM_KEYS`]; `None` for a value that is not valid
    /// JSON of its type.
    ///
    /// # Errors
    ///
    /// The [`ItemError`] of a state whose shape is refused.
    pub(crate) fn from_header(values: [&str; 5]) -> Option<Result<Self, ItemError>> {
        let wire = Wire {
            parent_id: serde_json::from_str(values[0]).ok()?,
            hidden: serde_json::from_str(values[1]).ok()?,
            deleted_at: serde_json::from_str(values[2]).ok()?,
            purge_after: serde_json::from_str(values[3]).ok()?,
            order: serde_json::from_str(values[4]).ok()?,
        };
        Some(wire.into_state())
    }
}

/// The item state as its header lines hold it.
#[derive(Serialize, Deserialize)]
struct Wire {
    /// The parent identifier; empty at the top of the hierarchy.
    parent_id: String,
    /// The hidden flag.
    hidden: bool,
    /// When the item was deleted.
    deleted_at: Option<String>,
    /// When it may be purged.
    purge_after: Option<String>,
    /// The order key.
    order: Option<String>,
}

impl Wire {
    /// The checked state these lines describe.
    fn into_state(self) -> Result<ItemState, ItemError> {
        let deleted = match (self.deleted_at, self.purge_after) {
            (Some(deleted_at), Some(purge_after)) => Some(Deleted {
                deleted_at,
                purge_after,
            }),
            (None, None) => None,
            _ => return Err(ItemError::DeletedStateIncomplete),
        };
        let state = ItemState {
            parent_id: Some(self.parent_id).filter(|id| !id.is_empty()),
            hidden: self.hidden,
            deleted,
            order_key: self.order,
        };
        state.validate()?;
        Ok(state)
    }
}

/// `value` as one line of JSON. Strings, flags and options serialize
/// without failing.
fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

/// Both times of a deleted state are RFC 3339 UTC, and the purge time is
/// not earlier than the deletion time (owner decision 2026-12-12); the two
/// may be equal.
fn check_deleted(deleted: &Deleted) -> Result<(), ItemError> {
    if !is_rfc3339_utc(&deleted.deleted_at) {
        return Err(ItemError::InvalidDeletedAt);
    }
    if !is_rfc3339_utc(&deleted.purge_after) {
        return Err(ItemError::InvalidPurgeAfter);
    }
    if cmp_rfc3339_utc(&deleted.purge_after, &deleted.deleted_at) == Ordering::Less {
        return Err(ItemError::PurgeBeforeDeletion);
    }
    Ok(())
}

/// Whether `text` is a canonical UUID v4: `8-4-4-4-12` lowercase
/// hexadecimal digits with version 4 and the RFC 4122 variant. An uppercase
/// digit is refused: the stored string is lowercase
/// ([ADR 021](../../../../../resources/architecture/021-uuid-v4-identifiers.md)).
pub fn is_uuid_v4(text: &str) -> bool {
    let bytes = text.as_bytes();
    let shape = bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => *b == b'-',
            _ => b.is_ascii_digit() || (b'a'..=b'f').contains(b),
        });
    shape && bytes[14] == b'4' && matches!(bytes[19], b'8' | b'9' | b'a' | b'b')
}

/// Whether `key` is a listing order key: 1 to 64 bytes of `[0-9A-Za-z]`.
pub fn is_order_key(key: &str) -> bool {
    (1..=MAX_ORDER_KEY_BYTES).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The value of an order key digit; the key was checked by [`is_order_key`].
fn digit_value(digit: u8) -> usize {
    DIGITS.iter().position(|d| *d == digit).unwrap_or(0)
}

/// A listing order key that sorts bytewise after `before` and before
/// `after`, so an item placed between two neighbours gets a key of its own
/// and neither neighbour's record is written. `None` stands for no
/// neighbour on that side.
///
/// # Errors
///
/// [`ItemError::InvalidOrderKey`] for a neighbour's key that is not one;
/// [`ItemError::NeighboursOutOfOrder`] when `before` does not sort before
/// `after`; [`ItemError::NoRoomBetween`] when no key of at most 64 bytes
/// lies between them (the caller then gives the neighbours new keys).
pub fn order_key_between(before: Option<&str>, after: Option<&str>) -> Result<String, ItemError> {
    if before
        .into_iter()
        .chain(after)
        .any(|key| !is_order_key(key))
    {
        return Err(ItemError::InvalidOrderKey);
    }
    let low = before.map_or(&[][..], str::as_bytes);
    let high = after.map(str::as_bytes);
    if high.is_some_and(|high| low >= high) {
        return Err(ItemError::NeighboursOutOfOrder);
    }
    let key = midpoint(low, high);
    let fits = key.len() <= MAX_ORDER_KEY_BYTES
        && low < key.as_slice()
        && high.is_none_or(|high| key.as_slice() < high);
    if !fits {
        return Err(ItemError::NoRoomBetween);
    }
    String::from_utf8(key).map_err(|_| ItemError::NoRoomBetween)
}

/// A digit string between `low` and `high` read as base-62 fractions, a
/// missing `low` digit as 0 and a missing `high` as 1. At most
/// [`MAX_ORDER_KEY_BYTES`] + 1 digits are produced; the caller checks the
/// result, because some neighbours leave no room (`A` and `A0`).
fn midpoint(low: &[u8], high: Option<&[u8]>) -> Vec<u8> {
    let mut key = Vec::new();
    let mut bounded = high;
    for index in 0..=MAX_ORDER_KEY_BYTES {
        let floor = low.get(index).map_or(0, |d| digit_value(*d));
        let ceiling = match bounded {
            Some(high) => high.get(index).map_or(0, |d| digit_value(*d)),
            None => BASE,
        };
        if ceiling > floor + 1 {
            key.push(DIGITS[(floor + ceiling) / 2]);
            return key;
        }
        key.push(DIGITS[floor]);
        if ceiling > floor {
            // The key now sorts below `high` whatever follows.
            bounded = None;
        }
    }
    key
}

/// One item among its siblings, as the listing order needs it.
#[derive(Clone, Copy, Debug)]
pub struct Sibling<'a> {
    /// Its listing order key, when it was placed.
    pub order_key: Option<&'a str>,
    /// Its name: a file's display name or an aggregate's title, as bytes.
    pub name: &'a [u8],
    /// Its identifier.
    pub identifier: &'a str,
}

/// The listing order of two siblings: an item with an order key comes
/// before one without; two keys compare bytewise; items whose keys are
/// equal or absent are ordered by name and then by identifier, both
/// bytewise.
pub fn compare_siblings(a: &Sibling<'_>, b: &Sibling<'_>) -> Ordering {
    let by_key = match (a.order_key, b.order_key) {
        (Some(a), Some(b)) => a.as_bytes().cmp(b.as_bytes()),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    by_key
        .then_with(|| a.name.cmp(b.name))
        .then_with(|| a.identifier.as_bytes().cmp(b.identifier.as_bytes()))
}
