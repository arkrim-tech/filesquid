//! The aggregate record `<aggregate-uuid>.metadata.md` (MD-S-015;
//! [ADR 042](../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)).
//!
//! Every grouping that is described as a whole (a library, a collection, a
//! folder, a virtual collection) is its own OCFL object holding only
//! metadata, and an [`AggregateRecord`] is that object's record: its
//! identifier, its type, the same item state as a file record
//! ([`ItemState`]: parent link, hidden flag, deleted state, order key), its
//! required `dcterms:title` and its other descriptive statements. By type it
//! also holds a library's creation record and optional retention period, or
//! a virtual collection's ordered member list.
//!
//! ```text
//! ---
//! schema: filesquid.aggregate.v1
//! identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab"
//! type: "folder"
//! parent_id: "7b0c2f8e-1111-4222-8333-444455556666"
//! hidden: false
//! deleted_at: null
//! purge_after: null
//! order: null
//! dcterms:
//!   isPartOf: "urn:uuid:7b0c2f8e-1111-4222-8333-444455556666"
//!   title: Letters
//! ---
//! ```
//!
//! A `library` record adds the lines `creation: {...}` and
//! `retention_days: <n or null>` after `order`; a `virtual-collection`
//! record ends its front matter with `members:` and one `  - "<uuid>"` line
//! per member, in order.
//!
//! The crate checks the shape of a record only. Whether the parent exists,
//! is of an allowed type or would make a cycle, and which types may nest, is
//! the caller's check (API-S-039). The record is pure data, reads no
//! filesystem and builds for `wasm32`; the `ocfl` store persists it, one
//! OCFL version per change.
//!
//! [`AggregateRecord::scrubbed`] is the outgoing copy for exports and
//! shares: the [`IdentityClass::OriginalName`] class withholds the title as
//! it withholds a file's display name, written as the header line
//! `title: {"unavailable":"withheld_by_policy"}`. Such a copy reads back,
//! but the store refuses to save it ([`AggregateError::TitleWithheld`]).

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::fact::{Fact, Reason};
use crate::file_record::{
    check_parent_statement, read_item, take_parent_statement, with_parent_statement, RecordError,
    IS_PART_OF,
};
use crate::import::scrub::IdentityClass;
use crate::import::time::is_rfc3339_utc;
use crate::item::{is_uuid_v4, ItemError, ItemState, ITEM_KEYS, PARENT_URN_PREFIX};
use crate::markdown;
use crate::record::Record;
use crate::MetadataNamespace;

/// The versioned schema identifier at the top of every aggregate record.
pub const SCHEMA: &str = "filesquid.aggregate.v1";

/// Longest type name, in bytes.
pub const MAX_TYPE_BYTES: usize = 64;

/// Longest title, in bytes.
pub const MAX_TITLE_BYTES: usize = 1024;

/// Most members a virtual collection's record accepts (owner decision
/// 2026-12-11, ADR 042 Decision 10).
pub const MAX_MEMBERS: usize = 100_000;

/// Shortest retention period of a library, in whole days (owner decision
/// 2026-12-12, verbatim: "confirm the 1 to 3,650 days range"). ADR 041
/// Decision 10 defines the period.
pub const MIN_RETENTION_DAYS: u32 = 1;

/// Longest retention period of a library, in whole days (owner decision
/// 2026-12-12, verbatim: "confirm the 1 to 3,650 days range"). ADR 041
/// Decision 10 defines the period.
pub const MAX_RETENTION_DAYS: u32 = 3650;

/// The reserved type of a library's one aggregate.
pub const TYPE_LIBRARY: &str = "library";

/// The type of a collection.
pub const TYPE_COLLECTION: &str = "collection";

/// The type of a folder.
pub const TYPE_FOLDER: &str = "folder";

/// The type of a virtual collection: an ordered reference list.
pub const TYPE_VIRTUAL_COLLECTION: &str = "virtual-collection";

/// The types the MVP creates. The vocabulary of types is open (ADR 042
/// Decision 2): a record of any type name that fits the grammar is valid,
/// and this list is never used to refuse one.
pub const BUILT_IN_TYPES: [&str; 4] = [
    TYPE_LIBRARY,
    TYPE_COLLECTION,
    TYPE_FOLDER,
    TYPE_VIRTUAL_COLLECTION,
];

/// Longest text field of a creation record, in bytes.
const MAX_CREATION_FIELD_BYTES: usize = 255;

/// The Dublin Core term that holds the title.
const TITLE: &str = "title";

/// Why an aggregate record was refused. Messages carry no stored value.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AggregateError {
    /// The identifier is not a UUID v4.
    #[error("the aggregate identifier must be a UUID v4")]
    InvalidIdentifier,
    /// The type is not 1 to 64 bytes of `[a-z0-9-]`.
    #[error("the aggregate type must be 1 to 64 bytes of lowercase letters, digits and hyphens")]
    InvalidType,
    /// The title is missing, blank or over 1,024 bytes.
    #[error("the title must be 1 to 1,024 bytes and not blank")]
    InvalidTitle,
    /// The parent link, the deleted state or the order key is invalid.
    #[error("invalid item state: {0}")]
    Item(#[from] ItemError),
    /// A `library` record has no creation record.
    #[error("a library record needs its creation record")]
    CreationRequired,
    /// A record of another type than `library` holds a creation record.
    #[error("only a library record holds a creation record")]
    CreationNotAllowed,
    /// The creation record's time is not RFC 3339 UTC, or a text field is
    /// empty, over 255 bytes or holds a control character.
    #[error("the creation record needs an RFC 3339 UTC time and three short text fields")]
    InvalidCreation,
    /// A record of another type than `library` holds a retention period.
    #[error("only a library record holds a retention period")]
    RetentionNotAllowed,
    /// The retention period is outside 1 to 3,650 whole days.
    #[error("the retention period must be 1 to 3,650 whole days")]
    RetentionOutOfRange,
    /// A record of another type than `virtual-collection` lists members.
    #[error("only a virtual collection lists members")]
    MembersNotAllowed,
    /// A member is not a UUID v4.
    #[error("a member must be a UUID v4")]
    InvalidMember,
    /// A member is listed twice.
    #[error("a member is listed twice")]
    DuplicateMember,
    /// The list holds more than 100,000 members.
    #[error("a virtual collection lists at most 100,000 members")]
    TooManyMembers,
    /// The text is not an aggregate record of schema `filesquid.aggregate.v1`.
    #[error("not a filesquid.aggregate.v1 aggregate record")]
    UnsupportedSchema,
    /// A header field is missing.
    #[error("the aggregate record lacks `{0}`")]
    MissingField(&'static str),
    /// The text is not well formed.
    #[error("malformed aggregate record: {0}")]
    Malformed(&'static str),
    /// A save changed the recorded identifier.
    #[error("the recorded aggregate identifier cannot change")]
    IdentifierChanged,
    /// The record's identifier is not the one of the OCFL object it is
    /// kept in: an aggregate's object is `urn:uuid:<identifier>` (ADR 042
    /// Decision 1).
    #[error("the aggregate identifier does not name the object the record is kept in")]
    BoundToOtherObject,
    /// The record is an outgoing copy whose title is withheld by policy
    /// ([`AggregateRecord::scrubbed`]): it goes into exports and shares
    /// only, never back into the library.
    #[error("an outgoing copy with the title withheld cannot be saved or retitled")]
    TitleWithheld,
}

/// A library's creation record: when and by which FileSquid build it was
/// created.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Creation {
    /// When the library was created (RFC 3339 UTC).
    pub created_at: String,
    /// The FileSquid version that created it.
    pub filesquid_version: String,
    /// That version's build.
    pub filesquid_build: String,
    /// The distribution that created it.
    pub distribution: String,
}

/// The metadata record of one aggregate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateRecord {
    /// The aggregate's identifier, a UUID v4.
    identifier: String,
    /// The type name.
    kind: String,
    /// The parent link, hidden flag, deleted state and order key.
    item: ItemState,
    /// A library's creation record.
    creation: Option<Creation>,
    /// A library's own retention period, in whole days.
    retention_days: Option<u32>,
    /// A virtual collection's members, in order.
    members: Vec<String>,
    /// The descriptive statements, `dcterms:title` among them, and the
    /// Markdown body; without the `dcterms:isPartOf` of the parent link.
    statements: Record,
    /// Whether this is an outgoing copy with the title withheld by policy;
    /// the statements then hold no `dcterms:title`.
    title_withheld: bool,
}

impl AggregateRecord {
    /// A record for a new aggregate of type `kind` titled `title`, at the
    /// top of the hierarchy, shown, undeleted and unplaced.
    ///
    /// # Errors
    ///
    /// [`AggregateError::InvalidIdentifier`], [`AggregateError::InvalidType`],
    /// [`AggregateError::InvalidTitle`], or
    /// [`AggregateError::CreationRequired`] for the type `library` (use
    /// [`library`](Self::library)).
    pub fn new(identifier: &str, kind: &str, title: &str) -> Result<Self, AggregateError> {
        Self::build(identifier, kind, title, None)
    }

    /// A record for a library's one aggregate, with its creation record.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new), and [`AggregateError::InvalidCreation`].
    pub fn library(
        identifier: &str,
        title: &str,
        creation: Creation,
    ) -> Result<Self, AggregateError> {
        Self::build(identifier, TYPE_LIBRARY, title, Some(creation))
    }

    /// A checked record of the given parts.
    fn build(
        identifier: &str,
        kind: &str,
        title: &str,
        creation: Option<Creation>,
    ) -> Result<Self, AggregateError> {
        let mut statements = Record::default();
        statements.insert(MetadataNamespace::Dcterms, TITLE, title.to_string());
        let record = Self {
            identifier: identifier.to_string(),
            kind: kind.to_string(),
            item: ItemState::default(),
            creation,
            retention_days: None,
            members: Vec::new(),
            statements,
            title_withheld: false,
        };
        record.validate()?;
        Ok(record)
    }

    /// The aggregate's identifier.
    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    /// The type name.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The title (`dcterms:title`); empty in an outgoing copy whose title is
    /// withheld ([`title_withheld`](Self::title_withheld)).
    pub fn title(&self) -> &str {
        let title = self.statements.get("dcterms:title");
        title.map_or("", |statement| statement.value.as_str())
    }

    /// Rename: change the title only.
    ///
    /// # Errors
    ///
    /// [`AggregateError::InvalidTitle`]; [`AggregateError::TitleWithheld`]
    /// for an outgoing copy. Nothing changes.
    pub fn set_title(&mut self, title: &str) -> Result<(), AggregateError> {
        if self.title_withheld {
            return Err(AggregateError::TitleWithheld);
        }
        if !valid_title(title) {
            return Err(AggregateError::InvalidTitle);
        }
        self.statements
            .insert(MetadataNamespace::Dcterms, TITLE, title.to_string());
        Ok(())
    }

    /// Whether this is an outgoing copy with the title withheld by policy.
    /// The `ocfl` store refuses to save such a record.
    pub fn title_withheld(&self) -> bool {
        self.title_withheld
    }

    /// The item state: the parent link, the hidden flag, the deleted state
    /// and the listing order key.
    pub fn item(&self) -> &ItemState {
        &self.item
    }

    /// The item state, for a move, a hide, a delete, a restore or a
    /// placement. Each setter checks its value.
    pub fn item_mut(&mut self) -> &mut ItemState {
        &mut self.item
    }

    /// A library's creation record; `None` for every other type.
    pub fn creation(&self) -> Option<&Creation> {
        self.creation.as_ref()
    }

    /// A library's own retention period in whole days, when the owner set
    /// one.
    pub fn retention_days(&self) -> Option<u32> {
        self.retention_days
    }

    /// Set a library's retention period, or clear it with `None`.
    ///
    /// # Errors
    ///
    /// [`AggregateError::RetentionNotAllowed`] for another type than
    /// `library`, also when `days` is `None`;
    /// [`AggregateError::RetentionOutOfRange`] outside
    /// [`MIN_RETENTION_DAYS`] to [`MAX_RETENTION_DAYS`]. Nothing changes.
    pub fn set_retention_days(&mut self, days: Option<u32>) -> Result<(), AggregateError> {
        if self.kind != TYPE_LIBRARY {
            return Err(AggregateError::RetentionNotAllowed);
        }
        check_retention(&self.kind, days)?;
        self.retention_days = days;
        Ok(())
    }

    /// A virtual collection's members, in order; empty for every other type.
    pub fn members(&self) -> &[String] {
        &self.members
    }

    /// Replace a virtual collection's member list.
    ///
    /// # Errors
    ///
    /// [`AggregateError::MembersNotAllowed`] for another type than
    /// `virtual-collection`, also for an empty list;
    /// [`AggregateError::TooManyMembers`],
    /// [`AggregateError::InvalidMember`] or
    /// [`AggregateError::DuplicateMember`]. Nothing changes.
    pub fn set_members(&mut self, members: Vec<String>) -> Result<(), AggregateError> {
        if self.kind != TYPE_VIRTUAL_COLLECTION {
            return Err(AggregateError::MembersNotAllowed);
        }
        check_members(&self.kind, &members)?;
        self.members = members;
        Ok(())
    }

    /// Add `member` at the end of a virtual collection's list.
    ///
    /// # Errors
    ///
    /// As [`set_members`](Self::set_members). Nothing changes.
    pub fn push_member(&mut self, member: &str) -> Result<(), AggregateError> {
        if self.kind != TYPE_VIRTUAL_COLLECTION {
            return Err(AggregateError::MembersNotAllowed);
        }
        if self.members.len() >= MAX_MEMBERS {
            return Err(AggregateError::TooManyMembers);
        }
        if !is_uuid_v4(member) {
            return Err(AggregateError::InvalidMember);
        }
        if self.members.iter().any(|listed| listed == member) {
            return Err(AggregateError::DuplicateMember);
        }
        self.members.push(member.to_string());
        Ok(())
    }

    /// The descriptive statements, the title among them, and the body.
    pub fn statements(&self) -> &Record {
        &self.statements
    }

    /// The descriptive statements and body, for editing. The header and the
    /// member list are not reachable through it; a record left without a
    /// valid `dcterms:title` fails [`validate`](Self::validate).
    pub fn statements_mut(&mut self) -> &mut Record {
        &mut self.statements
    }

    /// This record with its statements replaced; the header and the member
    /// list stay.
    #[must_use]
    pub fn with_statements(mut self, statements: Record) -> Self {
        self.statements = statements;
        self
    }

    /// The outgoing copy of the record for an export or share (MD-S-015):
    /// when `classes` holds [`IdentityClass::OriginalName`] the title is
    /// withheld by policy, as a file's display name is. Everything else
    /// stays. The copy renders and reads back, but the store refuses to
    /// save it.
    #[must_use]
    pub fn scrubbed(&self, classes: &[IdentityClass]) -> AggregateRecord {
        let mut copy = self.clone();
        if classes.contains(&IdentityClass::OriginalName) {
            copy.statements.statements.retain(|s| !is_title(s));
            copy.title_withheld = true;
        }
        copy
    }

    /// Check the record's shape: identifier, type, title, item state and
    /// its agreement with any `dcterms:isPartOf` statement, and the fields
    /// its type allows.
    ///
    /// # Errors
    ///
    /// The first rule that fails, as an [`AggregateError`].
    pub fn validate(&self) -> Result<(), AggregateError> {
        if !is_uuid_v4(&self.identifier) {
            return Err(AggregateError::InvalidIdentifier);
        }
        if !valid_type(&self.kind) {
            return Err(AggregateError::InvalidType);
        }
        self.validate_title()?;
        self.item.validate()?;
        check_parent_statement(&self.item, &self.statements)?;
        check_creation(&self.kind, self.creation.as_ref())?;
        check_retention(&self.kind, self.retention_days)?;
        check_members(&self.kind, &self.members)
    }

    /// The title rule: a valid `dcterms:title`, or none in an outgoing copy
    /// whose title is withheld.
    fn validate_title(&self) -> Result<(), AggregateError> {
        let title = self.statements.get("dcterms:title");
        match (self.title_withheld, title) {
            (true, None) => Ok(()),
            (false, Some(title)) if valid_title(&title.value) => Ok(()),
            _ => Err(AggregateError::InvalidTitle),
        }
    }

    /// The rule of a save over `base`: the identifier stays.
    ///
    /// # Errors
    ///
    /// [`AggregateError::IdentifierChanged`].
    pub fn check_extends(&self, base: &AggregateRecord) -> Result<(), AggregateError> {
        if self.identifier != base.identifier {
            return Err(AggregateError::IdentifierChanged);
        }
        Ok(())
    }

    /// The rule of the object a record is kept in: an aggregate's OCFL
    /// object is `urn:uuid:<identifier>` (ADR 042 Decision 1, ADR 021), so
    /// `object_id` must be exactly that. The `ocfl` store checks it on every
    /// save and every read.
    ///
    /// # Errors
    ///
    /// [`AggregateError::BoundToOtherObject`].
    pub fn check_object(&self, object_id: &str) -> Result<(), AggregateError> {
        if object_id.strip_prefix(PARENT_URN_PREFIX) == Some(self.identifier.as_str()) {
            return Ok(());
        }
        Err(AggregateError::BoundToOtherObject)
    }

    /// Render the record as `<aggregate-uuid>.metadata.md` text. The parent
    /// link is written in the header and as `dcterms:isPartOf`.
    pub fn to_markdown(&self) -> String {
        let statements = with_parent_statement(&self.item, &self.statements);
        markdown::render(&statements, &self.header(), &self.member_block())
    }

    /// Parse the text of a `<aggregate-uuid>.metadata.md`.
    ///
    /// # Errors
    ///
    /// [`AggregateError::UnsupportedSchema`] for text that is not a
    /// `filesquid.aggregate.v1` record; [`AggregateError::Malformed`] for
    /// a text that opens a front matter and names that schema in it,
    /// exactly or in another letter case or spacing, but is not written as
    /// the record is: it never closes the front matter, starts with a byte
    /// order mark or white space, has a carriage return in its front
    /// matter, or its schema line is not exactly
    /// `schema: filesquid.aggregate.v1`; [`AggregateError::MissingField`],
    /// [`AggregateError::Malformed`] (also for a top-level line the format
    /// does not have, or has twice), [`AggregateError::Item`] (also when
    /// `parent_id` and `dcterms:isPartOf` disagree), any validation
    /// failure, or a text that would not be written back as it is: a
    /// `creation`, `retention_days` or `members:` line on a type that does
    /// not have the field, even when its value is null or empty, or a
    /// `library` without `retention_days` or a `virtual-collection` without
    /// `members:`.
    pub fn from_markdown(text: &str) -> Result<Self, AggregateError> {
        let front = front_matter(text).ok_or_else(|| unreadable(text))?;
        let header = Header::read(front)?;
        let statements = take_parent_statement(&header.item, markdown::from_markdown(text))?;
        let record = Self {
            identifier: header.identifier,
            kind: header.kind,
            item: header.item,
            creation: header.creation,
            retention_days: header.retention_days,
            members: read_members(front)?,
            statements,
            title_withheld: header.title_withheld,
        };
        record.validate()?;
        header.lines.check_for(&record.kind)?;
        Ok(record)
    }

    /// The schema and header lines.
    fn header(&self) -> String {
        let mut out = format!("schema: {SCHEMA}\n");
        push_json(&mut out, "identifier", &self.identifier);
        push_json(&mut out, "type", &self.kind);
        out.push_str(&self.item.header_lines());
        if self.kind == TYPE_LIBRARY {
            push_json(&mut out, "creation", &self.creation);
            push_json(&mut out, "retention_days", &self.retention_days);
        }
        if self.title_withheld {
            let withheld = Fact::<()>::unavailable(Reason::WithheldByPolicy);
            push_json(&mut out, TITLE, &withheld);
        }
        out
    }

    /// The `members:` list of a virtual collection, one JSON string per
    /// line; empty for every other type.
    fn member_block(&self) -> String {
        if self.kind != TYPE_VIRTUAL_COLLECTION {
            return String::new();
        }
        let mut out = String::from("members:\n");
        for member in &self.members {
            out.push_str("  - ");
            out.push_str(&to_json(member));
            out.push('\n');
        }
        out
    }
}

/// Whether `statement` is `dcterms:title`.
fn is_title(statement: &crate::record::Statement) -> bool {
    statement.namespace == MetadataNamespace::Dcterms && statement.term == TITLE
}

/// One header line `key: <json>`.
fn push_json<T: Serialize>(out: &mut String, key: &str, value: &T) {
    out.push_str(key);
    out.push_str(": ");
    out.push_str(&to_json(value));
    out.push('\n');
}

/// `value` as one line of JSON. The record types serialize without failing.
fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

/// The front matter between the opening `---` line, which is the very
/// start of the text, and the closing line, which is exactly `---`. White
/// space before the opening line is not skipped: the record is written
/// without any (owner decision 2026-12-12). A line that only starts with
/// `---` (`----`, `---notes`, `--- `) does not close the front matter, so
/// it cannot hide the lines after it from the checks. The loop is bounded
/// by the lines of the text.
fn front_matter(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("---\n")?;
    let mut end = 0;
    for line in rest.split_inclusive('\n') {
        if line == "---\n" || line == "---" {
            let front = &rest[..end];
            return Some(front.strip_suffix('\n').unwrap_or(front));
        }
        end += line.len();
    }
    None
}

/// Check the schema line among the top-level `lines` of a front matter.
///
/// # Errors
///
/// [`AggregateError::UnsupportedSchema`] when no line names the aggregate
/// schema ([`names_schema_line`]): the text is some other record.
/// [`AggregateError::Malformed`] when a line names it but is not exactly
/// `schema: filesquid.aggregate.v1`: it has trailing white space, other
/// spacing or another letter case (owner decision 2026-12-12).
fn check_schema_line(lines: &[&str]) -> Result<(), AggregateError> {
    let Some(line) = lines.iter().find(|line| names_schema_line(line)) else {
        return Err(AggregateError::UnsupportedSchema);
    };
    if line.strip_prefix("schema: ") == Some(SCHEMA) {
        return Ok(());
    }
    Err(AggregateError::Malformed(
        "the schema line of an aggregate record is exactly `schema: filesquid.aggregate.v1`",
    ))
}

/// Whether `line` names the aggregate schema, exactly or nearly: its key
/// is `schema` and its value is `filesquid.aggregate.v1`, both compared
/// without regard to ASCII letter case and to white space around them. A
/// near miss is an aggregate record that is malformed, never another kind
/// of record.
fn names_schema_line(line: &str) -> bool {
    line.split_once(':').is_some_and(|(key, value)| {
        key.trim().eq_ignore_ascii_case("schema") && value.trim().eq_ignore_ascii_case(SCHEMA)
    })
}

/// Why a text in which [`front_matter`] finds no front matter is not read.
///
/// The answer decides what a statements-only read or save does with the
/// text, so it is exact:
///
/// - A text that **names the aggregate schema** ([`names_schema`]) is an
///   aggregate record that is broken: [`AggregateError::Malformed`]. It has
///   no line that is exactly `---` to close it, or it starts with a byte
///   order mark or with white space, or its lines end in a carriage return and a line feed, or
///   its opening `---` line has trailing white space. The record is written
///   from its first byte with line feeds and no byte order mark, so none of
///   these can be an unchanged record.
/// - Any other text is not an aggregate record at all:
///   [`AggregateError::UnsupportedSchema`]. That is an empty text, a text
///   without a front matter, a plain `metadata.md`, a file record, and a
///   text whose schema line names another identifier.
///
/// A caller may read a text of the second kind as some other record; it
/// must never do that with one of the first kind.
fn unreadable(text: &str) -> AggregateError {
    if !names_schema(text) {
        return AggregateError::UnsupportedSchema;
    }
    if text.starts_with("---\n") && !text.contains('\r') {
        return AggregateError::Malformed("the front matter of an aggregate record is not closed");
    }
    AggregateError::Malformed(
        "an aggregate record opens with a `---` line at its very start, has line feed line endings and no byte order mark",
    )
}

/// Whether `text` opens a front matter and names the aggregate schema in
/// it: after any leading white space and byte order marks, in either
/// order, its first line is `---`, with or without trailing white space,
/// and a top-level line before the closing line, or before the end of the
/// text when there is none, names the schema ([`names_schema_line`]).
///
/// The closing line is the one [`front_matter`] closes on: a line that is
/// exactly `---`. A line that only looks like it (`--- `, or `---` and a
/// carriage return) closes nothing here either, so it cannot hide a schema
/// line after it and have a broken aggregate record read as a plain
/// record. A schema line after a line that is exactly `---` is in the body
/// and does not count. In a text whose lines all end in a carriage return
/// and a line feed no line is exactly `---`, so every top-level line of it
/// counts. A carriage return at the end of the schema line does not hide
/// it. The loop is bounded by the lines of the text.
fn names_schema(text: &str) -> bool {
    let text = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let mut lines = text.split('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return false;
    }
    lines
        .take_while(|line| *line != "---")
        .any(|line| !line.starts_with(' ') && names_schema_line(line))
}

/// The parsed header lines.
struct Header {
    /// `identifier`.
    identifier: String,
    /// `type`.
    kind: String,
    /// The five item state lines.
    item: ItemState,
    /// `creation`, when the record has the line.
    creation: Option<Creation>,
    /// `retention_days`, when the record has the line.
    retention_days: Option<u32>,
    /// Whether a `title` header line lists the title as withheld by policy.
    title_withheld: bool,
    /// Which of the lines that only some types have are in the text.
    lines: TypeLines,
}

/// Which of the lines that belong to one type only a text holds, whatever
/// their value. A line that is null or empty still shows in the text, so a
/// record that accepted it on another type would not be written back byte
/// for byte (MD-S-015).
struct TypeLines {
    /// A `creation:` line.
    creation: bool,
    /// A `retention_days:` line.
    retention_days: bool,
    /// The `members:` line.
    members: bool,
}

impl TypeLines {
    /// The lines of `front`.
    fn read(front: &str) -> Self {
        let has = |start: &str| front.lines().any(|line| line.starts_with(start));
        Self {
            creation: has("creation: "),
            retention_days: has("retention_days: "),
            members: front.lines().any(|line| line == "members:"),
        }
    }

    /// Check the lines against the type `kind`: a `library` has
    /// `creation` and `retention_days`, a `virtual-collection` has
    /// `members:`, and no other type has any of the three.
    fn check_for(&self, kind: &str) -> Result<(), AggregateError> {
        let library = kind == TYPE_LIBRARY;
        let list = kind == TYPE_VIRTUAL_COLLECTION;
        match (library, self.creation, self.retention_days) {
            (false, true, _) => return Err(AggregateError::CreationNotAllowed),
            (false, _, true) => return Err(AggregateError::RetentionNotAllowed),
            (true, false, _) => return Err(AggregateError::CreationRequired),
            (true, _, false) => return Err(AggregateError::MissingField("retention_days")),
            _ => {}
        }
        match (list, self.members) {
            (false, true) => Err(AggregateError::MembersNotAllowed),
            (true, false) => Err(AggregateError::MissingField("members")),
            _ => Ok(()),
        }
    }
}

impl Header {
    /// Read and check the schema and header lines of `front`.
    fn read(front: &str) -> Result<Self, AggregateError> {
        let lines: Vec<&str> = front.lines().filter(|l| !l.starts_with(' ')).collect();
        check_schema_line(&lines)?;
        if front.contains('\r') {
            return Err(AggregateError::Malformed(
                "an aggregate record has line feed line endings, without carriage returns",
            ));
        }
        check_lines(front)?;
        let find = |key: &str| -> Option<&str> {
            let prefix = format!("{key}: ");
            lines.iter().find_map(|l| l.strip_prefix(prefix.as_str()))
        };
        let required = |key: &'static str| find(key).ok_or(AggregateError::MissingField(key));
        let item_value = |key: &'static str| find(key).ok_or(RecordError::MissingField(key));
        Ok(Self {
            identifier: parse(required("identifier")?)?,
            kind: parse(required("type")?)?,
            item: read_item(&item_value).map_err(item_error)?,
            creation: find("creation").map(parse).transpose()?.flatten(),
            retention_days: find("retention_days")
                .map(read_retention)
                .transpose()?
                .flatten(),
            title_withheld: find(TITLE).map(read_withheld).transpose()?.is_some(),
            lines: TypeLines::read(front),
        })
    }
}

/// The keys of the header lines of an aggregate record besides the item
/// state: the schema, the identifier, the type, a library's two lines and
/// the withheld title of an outgoing copy.
const HEADER_KEYS: [&str; 6] = [
    "schema",
    "identifier",
    "type",
    "creation",
    "retention_days",
    TITLE,
];

/// Refuse a front matter with a top-level line an aggregate record does
/// not have, or has twice: it would be read and then left out of the next
/// save.
fn check_lines(front: &str) -> Result<(), AggregateError> {
    let mut keys = HEADER_KEYS.to_vec();
    keys.extend(ITEM_KEYS);
    markdown::check_top_level_lines(front, &keys, "members").map_err(AggregateError::Malformed)?;
    markdown::check_term_given_once(front, "dcterms", IS_PART_OF).map_err(AggregateError::Malformed)
}

/// The error of reading the item state lines, as an aggregate error.
fn item_error(err: RecordError) -> AggregateError {
    match err {
        RecordError::Item(item) => AggregateError::Item(item),
        RecordError::MissingField(key) => AggregateError::MissingField(key),
        _ => AggregateError::Malformed("an item state value is not valid"),
    }
}

/// Parse one header value.
fn parse<T: for<'de> Deserialize<'de>>(json: &str) -> Result<T, AggregateError> {
    serde_json::from_str(json).map_err(|_| AggregateError::Malformed("a header value is not valid"))
}

/// A `retention_days` value: `null` or a whole number of days. A number
/// that is not a whole `u32` is out of range.
fn read_retention(json: &str) -> Result<Option<u32>, AggregateError> {
    serde_json::from_str(json).map_err(|_| AggregateError::RetentionOutOfRange)
}

/// A `title` header line must list the title as withheld by policy; a
/// title that is known lives in `dcterms:title`.
fn read_withheld(json: &str) -> Result<(), AggregateError> {
    let fact: Fact<String> = parse(json)?;
    match fact {
        Fact::Unavailable(u) if u.unavailable == Reason::WithheldByPolicy => Ok(()),
        _ => Err(AggregateError::Malformed(
            "a `title` header line may only list the title as withheld by policy",
        )),
    }
}

/// Read the `members:` list of `front`: the `  - <json>` lines after
/// `members:`, at most [`MAX_MEMBERS`] of them.
fn read_members(front: &str) -> Result<Vec<String>, AggregateError> {
    let lines = front.lines().skip_while(|l| *l != "members:").skip(1);
    let mut members = Vec::new();
    for line in lines {
        let json = line.strip_prefix("  - ").ok_or(AggregateError::Malformed(
            "a line after `members:` is not a member",
        ))?;
        if members.len() >= MAX_MEMBERS {
            return Err(AggregateError::TooManyMembers);
        }
        let member = serde_json::from_str(json).map_err(|_| AggregateError::InvalidMember)?;
        members.push(member);
    }
    Ok(members)
}

/// A type name of 1 to 64 bytes of `[a-z0-9-]`.
fn valid_type(kind: &str) -> bool {
    (1..=MAX_TYPE_BYTES).contains(&kind.len())
        && kind
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A title of 1 to 1,024 bytes that is not blank.
fn valid_title(title: &str) -> bool {
    (1..=MAX_TITLE_BYTES).contains(&title.len()) && !title.trim().is_empty()
}

/// A library has a valid creation record; no other type has one.
fn check_creation(kind: &str, creation: Option<&Creation>) -> Result<(), AggregateError> {
    match (kind == TYPE_LIBRARY, creation) {
        (true, None) => Err(AggregateError::CreationRequired),
        (false, Some(_)) => Err(AggregateError::CreationNotAllowed),
        (false, None) => Ok(()),
        (true, Some(creation)) => {
            let texts = [
                &creation.filesquid_version,
                &creation.filesquid_build,
                &creation.distribution,
            ];
            let valid = is_rfc3339_utc(&creation.created_at)
                && texts.iter().all(|text| valid_creation_text(text));
            if valid {
                Ok(())
            } else {
                Err(AggregateError::InvalidCreation)
            }
        }
    }
}

/// A creation record's text field: 1 to 255 bytes without control
/// characters.
fn valid_creation_text(text: &str) -> bool {
    (1..=MAX_CREATION_FIELD_BYTES).contains(&text.len()) && !text.chars().any(char::is_control)
}

/// Only a library has a retention period, of [`MIN_RETENTION_DAYS`] to
/// [`MAX_RETENTION_DAYS`] days.
fn check_retention(kind: &str, days: Option<u32>) -> Result<(), AggregateError> {
    let Some(days) = days else {
        return Ok(());
    };
    if kind != TYPE_LIBRARY {
        return Err(AggregateError::RetentionNotAllowed);
    }
    if !(MIN_RETENTION_DAYS..=MAX_RETENTION_DAYS).contains(&days) {
        return Err(AggregateError::RetentionOutOfRange);
    }
    Ok(())
}

/// Only a virtual collection lists members: at most [`MAX_MEMBERS`] UUIDs,
/// none twice.
fn check_members(kind: &str, members: &[String]) -> Result<(), AggregateError> {
    if members.is_empty() {
        return Ok(());
    }
    if kind != TYPE_VIRTUAL_COLLECTION {
        return Err(AggregateError::MembersNotAllowed);
    }
    if members.len() > MAX_MEMBERS {
        return Err(AggregateError::TooManyMembers);
    }
    if members.iter().any(|member| !is_uuid_v4(member)) {
        return Err(AggregateError::InvalidMember);
    }
    let mut seen = std::collections::HashSet::with_capacity(members.len());
    if members.iter().all(|member| seen.insert(member.as_str())) {
        return Ok(());
    }
    Err(AggregateError::DuplicateMember)
}
