//! The create-collection route (Task API-F2.32; API-S-019 **Create-collection route**, ADR 041
//! Decision 4):
//!
//! - `POST /api/v1/libraries/collections` (`files.write`): `{"envelope": CommandEnvelope,
//!   "input": {"library_id", "title"}}` with the scope `library:<library_id>` and the
//!   library's current revision, exactly the command the default UI's first use sends
//!   (`ClientLibrarySource.createCollection`). The answer is a `committed` `CommandOutcome`
//!   whose `result` is [`CreatedCollection`] `{collection_id, title}`, the title as the
//!   catalog stored it, so a repeated operation ID answers its first collection and title.
//!
//! The command runs through [`LibraryService::execute`] as
//! [`LibraryCommand::CreateCollection`], so the service checks the title and the revision,
//! answers a repeated operation ID with its first outcome, commits one catalog change (on the
//! desktop one snapshot version with its PROV-O activity) journaled as
//! `library.collection.create`, and announces `navigation.change`. A stale revision is HTTP
//! 409 with a `conflict` outcome. This handler journals only what it refuses itself, once,
//! with opaque IDs only: a body it cannot read or another scope (`invalid_request`), a library
//! the caller may not read or this host has not opened (`404 not_found`, journaled
//! `library_not_found`), and a host without a library registry (`503 unavailable`).

use crate::auth::{journal_entry, Action, Principal};
use crate::envelope::{self, Command};
use crate::error::{ApiError, ErrorCode};
use crate::journal::{JournalEntry, Level, Outcome};
use crate::library::{CommandRequest, LibraryCommand, LibraryError, LibraryService};
use crate::navigation::NodeRef;
use crate::operation::OperationId;
use crate::routes::Route;
use crate::ApiState;
use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Extension, Json};
use filesquid_core::{CollectionId, LibraryId};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// The route's path, relative to the API prefix.
pub const COLLECTIONS_PATH: &str = "/libraries/collections";

/// Journal operation of the command, and of the refusals this route makes itself.
pub const CREATE_COLLECTION_OPERATION: &str = "library.collection.create";

/// Journal error code of a library this host has not opened.
pub const LIBRARY_NOT_FOUND: &str = "library_not_found";

/// The route table of this module.
pub(crate) fn routes() -> Vec<Route> {
    vec![(
        COLLECTIONS_PATH,
        post(create_collection),
        Action::WriteFiles,
    )]
}

/// The input of the command: the library and the new collection's title.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCollectionInput {
    /// The library the collection is created in.
    pub library_id: LibraryId,
    /// The title shown to people (1 to 1,024 bytes, not blank).
    pub title: String,
}

/// The `result` of a committed create-collection command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CreatedCollection {
    /// The new collection's identifier (UUID v4).
    pub collection_id: String,
    /// Its title, as the catalog stored it.
    pub title: String,
}

/// A refusal this route makes itself: the API error and the code it is journaled with.
struct Refusal {
    error: ApiError,
    journal_code: &'static str,
}

impl Refusal {
    /// A refusal journaled with the API error's own code.
    fn of(error: ApiError) -> Self {
        let journal_code = error.code().as_str();
        Self {
            error,
            journal_code,
        }
    }
}

/// `POST /api/v1/libraries/collections`.
async fn create_collection(
    State(state): State<ApiState>,
    Extension(principal): Extension<Principal>,
    request: Result<Json<Command<CreateCollectionInput>>, JsonRejection>,
) -> Response {
    let actor = principal.actor();
    let Ok(Json(body)) = request else {
        let refusal = Refusal::of(invalid("The body is not a create-collection command."));
        return refuse(&state, actor, None, refusal).await;
    };
    let operation_id = body.envelope.operation_id().clone();
    let service = match check(&state, &principal, &body) {
        Ok(service) => service,
        Err(refusal) => return refuse(&state, actor, Some(&operation_id), refusal).await,
    };
    let run = move || create_in_catalog(&service, actor, body);
    match tokio::task::spawn_blocking(run).await {
        Ok(Ok(created)) => committed(&operation_id, created),
        Ok(Err(Failure::NotOpened)) => {
            refuse(&state, actor, Some(&operation_id), library_not_found()).await
        }
        Ok(Err(Failure::Lookup(err))) => {
            let refusal = Refusal::of(err.into());
            refuse(&state, actor, Some(&operation_id), refusal).await
        }
        Ok(Err(Failure::Command(err))) => {
            envelope::refusal(Some(&operation_id), ApiError::from(err))
        }
        Err(_) => ApiError::internal(CREATE_COLLECTION_OPERATION, "the command task failed")
            .into_response(),
    }
}

/// Why [`create_in_catalog`] created nothing.
enum Failure {
    /// This host has not opened the library; the route journals it.
    NotOpened,
    /// A catalog lookup failed; the route journals it.
    Lookup(LibraryError),
    /// The library service refused or failed the command and journaled it.
    Command(LibraryError),
}

/// Create the collection `body` names, once this host is known to have opened its library,
/// and answer it with the title the catalog stored. Catalog I/O, run on a blocking thread.
fn create_in_catalog(
    service: &LibraryService,
    actor: &str,
    body: Command<CreateCollectionInput>,
) -> Result<CreatedCollection, Failure> {
    let opened = service.has_library(&body.input.library_id);
    if !opened.map_err(Failure::Lookup)? {
        return Err(Failure::NotOpened);
    }
    let result = service
        .execute(actor, command_request(body))
        .map_err(Failure::Command)?;
    let collection_id = result
        .created_id
        .ok_or(Failure::Lookup(LibraryError::Internal))?;
    let id = CollectionId::new(collection_id.clone())
        .map_err(|_| Failure::Lookup(LibraryError::Internal))?;
    let title = service.collection_title(&id).map_err(Failure::Lookup)?;
    let title = title.ok_or(Failure::Lookup(LibraryError::Internal))?;
    Ok(CreatedCollection {
        collection_id,
        title,
    })
}

/// The installed library service, once the envelope's scope names the input's library and
/// the caller may read that library. Pure apart from the navigation's access check.
fn check(
    state: &ApiState,
    principal: &Principal,
    body: &Command<CreateCollectionInput>,
) -> Result<Arc<LibraryService>, Refusal> {
    let library = &body.input.library_id;
    let scope = format!("library:{}", library.as_str());
    envelope::check(body.envelope.clone(), (), &scope).map_err(|m| Refusal::of(invalid(m)))?;
    let service = state
        .library_service()
        .ok_or_else(|| Refusal::of(unavailable()))?;
    if !may_read(state, principal, library) {
        return Err(library_not_found());
    }
    Ok(service)
}

/// The library command of `body`: a collection at the library's top level, sorted by name.
/// Pure.
fn command_request(body: Command<CreateCollectionInput>) -> CommandRequest {
    CommandRequest {
        envelope: body.envelope,
        command: LibraryCommand::CreateCollection {
            library_id: body.input.library_id,
            title: body.input.title,
            folder_id: None,
            sort: Default::default(),
        },
    }
}

/// Whether `principal` may read `library`; every library on a host without navigation.
fn may_read(state: &ApiState, principal: &Principal, library: &LibraryId) -> bool {
    state
        .navigation()
        .is_none_or(|nav| nav.may_read(principal, &NodeRef::Library(library.clone())))
}

/// The `committed` answer with the new collection.
fn committed(operation_id: &OperationId, created: CreatedCollection) -> Response {
    match envelope::committed(operation_id, created) {
        Some(answer) => Json(answer).into_response(),
        None => ApiError::internal(
            CREATE_COLLECTION_OPERATION,
            "the answer could not be encoded",
        )
        .into_response(),
    }
}

/// `invalid_request` with `message`.
fn invalid(message: &str) -> ApiError {
    ApiError::new(ErrorCode::InvalidRequest, message)
}

/// `unavailable`: the host has no library registry.
fn unavailable() -> ApiError {
    ApiError::new(
        ErrorCode::Unavailable,
        "Collections cannot be created on this host yet. Try again shortly.",
    )
}

/// `not_found` for a library the caller may not read or this host has not opened.
fn library_not_found() -> Refusal {
    Refusal {
        error: ApiError::new(ErrorCode::NotFound, "That library is not known here."),
        journal_code: LIBRARY_NOT_FOUND,
    }
}

/// Journal `refusal` once, with opaque IDs only, and answer it.
async fn refuse(
    state: &ApiState,
    actor: &str,
    operation_id: Option<&OperationId>,
    refusal: Refusal,
) -> Response {
    let level = match refusal.error.code() {
        ErrorCode::Internal | ErrorCode::Unavailable => Level::Error,
        _ => Level::Warn,
    };
    let mut entry = JournalEntry::new(CREATE_COLLECTION_OPERATION, Outcome::Failed)
        .level(level)
        .actor(actor)
        .error_code(refusal.journal_code);
    if let Some(id) = operation_id {
        entry = entry.operation_id(id.as_str());
    }
    journal_entry(state, entry).await;
    envelope::refusal(operation_id, refusal.error)
}
