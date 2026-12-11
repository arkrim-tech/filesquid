//! Fixture of the create-collection route tests (Task API-F2.32; API-S-019 **Create-collection
//! route**): a desktop-style host whose library service runs over an in-memory catalog holding
//! the library "Family archive", driven through the router with the owner's token.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use filesquid_api::auth::{Authoriser, LaunchToken};
use filesquid_api::journal::{JournalEntry, JournalQuery, JournalStore, MemoryJournal};
use filesquid_api::library::{
    CommandRequest, LibraryCatalog, LibraryCommand, LibraryService, MemoryCatalog,
    NEW_LIBRARY_REVISION,
};
use filesquid_api::monitor::{Monitor, MonitorConfig, StaticHostChecks};
use filesquid_api::navigation::NavigationPublisher;
use filesquid_api::operation::{CommandEnvelope, ExpectedRevision, OperationId, OperationScope};
use filesquid_api::{router, ApiEvent, ApiState};
use filesquid_core::{LibraryId, RepositoryId};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::broadcast::Receiver;
use tower::ServiceExt;

/// The route under test.
pub const ROUTE: &str = "/api/v1/libraries/collections";
/// The library's name.
pub const LIBRARY_NAME: &str = "Family archive";
/// A library this host has never opened.
pub const UNKNOWN_LIBRARY: &str = "9c1d2e3f-4a5b-4c6d-8e7f-0a1b2c3d4e5f";

/// A host with a library service, its catalog and its journal.
pub struct CollectionHost {
    /// The API state the router serves.
    pub state: ApiState,
    /// The catalog behind the library service; it holds the committed journal entries.
    pub catalog: Arc<MemoryCatalog>,
    /// The library "Family archive".
    pub library: LibraryId,
    /// The events the host published, subscribed before any command.
    pub events: Receiver<ApiEvent>,
    token: String,
    monitor: Monitor,
    store: Arc<MemoryJournal>,
}

impl Drop for CollectionHost {
    fn drop(&mut self) {
        self.monitor.shutdown();
    }
}

impl CollectionHost {
    /// A host whose library service holds the library "Family archive".
    pub fn start() -> Self {
        let mut host = Self::without_service();
        let service = LibraryService::new(host.catalog.clone(), host.monitor.journal())
            .with_navigation(NavigationPublisher::new(host.state.events.clone()));
        host.library = create_library(&service);
        assert!(host.state.install_library_service(Arc::new(service)));
        host.events = host.state.events.subscribe();
        host
    }

    /// A host that has installed no library service (no library registry).
    pub fn without_service() -> Self {
        let state = ApiState::new();
        let token = LaunchToken::generate().expect("token");
        state.install_authoriser(Authoriser::desktop_owner(&token));
        let store = Arc::new(MemoryJournal::new("desktop"));
        let monitor = Monitor::start(
            store.clone(),
            Arc::new(StaticHostChecks::healthy()),
            MonitorConfig::new("desktop"),
            state.events.clone(),
        );
        state.install_monitor(monitor.clone());
        let events = state.events.subscribe();
        Self {
            state,
            catalog: Arc::new(MemoryCatalog::new()),
            library: LibraryId::new(UNKNOWN_LIBRARY).expect("id"),
            events,
            token: token.secret().to_string(),
            monitor,
            store,
        }
    }

    /// Whether the catalog holds the library (false on a host without a library service).
    pub fn holds_library(&self) -> bool {
        self.catalog.library(&self.library).expect("read").is_some()
    }

    /// The library's current revision.
    pub fn revision(&self) -> String {
        self.catalog
            .library(&self.library)
            .expect("read")
            .expect("the library")
            .revision
    }

    /// The command body for `title` in the library at `revision`, under `operation`.
    pub fn body(&self, title: &str, operation: &str, revision: &str) -> Value {
        let library = self.library.as_str();
        command_body(library, library, title, operation, revision)
    }

    /// `POST` `body` to the route with the owner's token; the status and the JSON body.
    pub async fn post(&self, body: &Value) -> (StatusCode, Value) {
        let request = Request::post(ROUTE)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let response = router(self.state.clone())
            .oneshot(request)
            .await
            .expect("answer");
        let status = response.status();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// The entries the catalog committed (one per committed command), oldest first.
    pub fn committed(&self) -> Vec<JournalEntry> {
        self.catalog.journal_entries()
    }

    /// The refusals the host journaled (handler and service), oldest first.
    pub fn refusals(&self) -> Vec<JournalEntry> {
        self.monitor.journal().flush();
        let all = JournalQuery {
            limit: 1000,
            ..Default::default()
        };
        self.store.query(&all).expect("query").entries
    }

    /// The topics of the events published since the host started, oldest first.
    pub fn topics(&mut self) -> Vec<String> {
        let mut topics = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            topics.push(event.topic.to_string());
        }
        topics
    }
}

/// The body `ClientLibrarySource.createCollection` sends: the envelope of scope
/// `library:<scope_library>` and the input `{library_id, title}`.
pub fn command_body(
    scope_library: &str,
    library: &str,
    title: &str,
    operation: &str,
    revision: &str,
) -> Value {
    json!({
        "envelope": {
            "schema_version": 1,
            "operation_id": operation,
            "expected_revision": revision,
            "scope": format!("library:{scope_library}"),
        },
        "input": { "library_id": library, "title": title },
    })
}

/// Create the library "Family archive" through `service`; answer its ID.
fn create_library(service: &LibraryService) -> LibraryId {
    let envelope = CommandEnvelope::new(
        OperationId::new("op-library").expect("op"),
        ExpectedRevision::new(NEW_LIBRARY_REVISION).expect("revision"),
        OperationScope::new("library").expect("scope"),
    );
    let request = CommandRequest {
        envelope,
        command: LibraryCommand::CreateLibrary {
            repository_id: RepositoryId::new("repository").expect("repository"),
            name: LIBRARY_NAME.into(),
        },
    };
    let created = service.execute("owner", request).expect("library");
    LibraryId::new(created.created_id.expect("library id")).expect("id")
}
