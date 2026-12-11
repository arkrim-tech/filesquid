//! Step definitions for `create_collection_route_API-S-019.feature` (Task API-F2.32; API-S-019
//! **Create-collection route**), driven through the router of the host of
//! [`crate::create_collection_fixture`].

use crate::create_collection_fixture::{
    command_body, CollectionHost, LIBRARY_NAME, UNKNOWN_LIBRARY,
};
use crate::MonitorWorld;
use axum::http::StatusCode;
use cucumber::{given, then, when};
use filesquid_api::journal::is_opaque;
use serde_json::Value;

/// Journal operation of the command.
const OPERATION: &str = "library.collection.create";

/// Per-scenario state of the create-collection steps.
#[derive(Default)]
pub struct CollectionWorld {
    host: Option<CollectionHost>,
    /// The revision the caller read, when it is not the library's current one.
    read_revision: Option<String>,
    /// The last command sent.
    body: Value,
    /// The last answer.
    status: Option<StatusCode>,
    answer: Value,
    /// The first answer of a repeated command, and the catalog commits after it.
    first: Value,
    commits: usize,
    /// The catalog commits before the step under test.
    commits_before: usize,
    revision_before: String,
}

impl CollectionWorld {
    fn host(&mut self) -> &mut CollectionHost {
        self.host.as_mut().expect("a host")
    }

    /// The revision the next command carries: the one the caller read, else the current one.
    fn revision(&mut self) -> String {
        let current = self.host().revision();
        self.read_revision.clone().unwrap_or(current)
    }

    /// Send `body`; keep the answer.
    async fn send(&mut self, body: Value) {
        let host = self.host.as_ref().expect("a host");
        let (status, answer) = host.post(&body).await;
        self.body = body;
        self.status = Some(status);
        self.answer = answer;
    }

    /// [`Self::mark`] when the host holds the library; a host without a library service
    /// holds none.
    fn mark_if_served(&mut self) {
        if self.host().holds_library() {
            self.mark();
        }
    }

    /// [`Self::revision`] when the host holds the library, else `fallback`.
    fn revision_or(&mut self, fallback: &str) -> String {
        if self.host().holds_library() {
            self.revision()
        } else {
            fallback.to_string()
        }
    }

    /// Remember the catalog's commits and the library's revision before the step under test.
    fn mark(&mut self) {
        self.commits_before = self.host().committed().len();
        self.revision_before = self.host().revision();
    }
}

#[given(expr = "create-collection library {string} opened by this host at its current revision")]
fn library_opened(w: &mut MonitorWorld, name: String) {
    assert_eq!(name, LIBRARY_NAME);
    w.collections.host = Some(CollectionHost::start());
}

#[given(expr = "create-collection host has no library registry")]
fn no_registry(w: &mut MonitorWorld) {
    w.collections.host = Some(CollectionHost::without_service());
}

#[given(expr = "create-collection library moved on after the caller read its revision")]
async fn library_moved_on(w: &mut MonitorWorld) {
    let read = w.collections.host().revision();
    let library = w.collections.host().library.as_str().to_string();
    let other = command_body(&library, &library, "Paintings", "op-moved-on", &read);
    w.collections.send(other).await;
    assert_eq!(w.collections.status, Some(StatusCode::OK));
    w.collections.read_revision = Some(read);
}

#[given(expr = "create-collection caller created {string} under one operation ID")]
async fn created_once(w: &mut MonitorWorld, title: String) {
    let revision = w.collections.revision();
    let body = w.collections.host().body(&title, "op-repeat", &revision);
    w.collections.send(body).await;
    assert_eq!(w.collections.status, Some(StatusCode::OK));
    w.collections.first = w.collections.answer.clone();
    w.collections.commits = w.collections.host().committed().len();
}

#[when(expr = "create-collection caller sends the command with the title {string}")]
async fn send_title(w: &mut MonitorWorld, title: String) {
    w.collections.mark_if_served();
    let revision = w.collections.revision_or("1");
    let library = w.collections.host().library.as_str().to_string();
    let body = command_body(&library, &library, &title, "op-send", &revision);
    w.collections.send(body).await;
}

#[when(expr = "create-collection caller sends the same command again")]
async fn send_again(w: &mut MonitorWorld) {
    let body = w.collections.body.clone();
    w.collections.send(body).await;
}

#[when(
    expr = "create-collection caller sends exactly the command the default UI's first use sends"
)]
async fn send_first_use(w: &mut MonitorWorld) {
    w.collections.mark();
    let revision = w.collections.revision();
    let library = w.collections.host().library.as_str().to_string();
    // `ClientLibrarySource.createCollection`: scope `library:<id>`, input {library_id, title}.
    let body = command_body(
        &library,
        &library,
        "untitled collection",
        "op-ui",
        &revision,
    );
    w.collections.send(body).await;
}

#[when(expr = "create-collection caller sends a blank title")]
async fn send_blank(w: &mut MonitorWorld) {
    send_title_as_is(w, String::new()).await;
}

#[when(expr = "create-collection caller sends a title of {int} bytes")]
async fn send_long(w: &mut MonitorWorld, bytes: usize) {
    send_title_as_is(w, "x".repeat(bytes)).await;
}

#[when(expr = "create-collection caller sends a scope naming another library")]
async fn send_other_scope(w: &mut MonitorWorld) {
    w.collections.mark();
    let revision = w.collections.revision();
    let library = w.collections.host().library.as_str().to_string();
    let body = command_body(UNKNOWN_LIBRARY, &library, "Drawings", "op-scope", &revision);
    w.collections.send(body).await;
}

#[when(expr = "create-collection caller sends a library this host has not opened")]
async fn send_unknown(w: &mut MonitorWorld) {
    w.collections.mark();
    let body = command_body(
        UNKNOWN_LIBRARY,
        UNKNOWN_LIBRARY,
        "Drawings",
        "op-unknown",
        "1",
    );
    w.collections.send(body).await;
}

/// Send the command for `title` in the library at its current revision.
async fn send_title_as_is(w: &mut MonitorWorld, title: String) {
    w.collections.mark();
    let revision = w.collections.revision();
    let body = w.collections.host().body(&title, "op-malformed", &revision);
    w.collections.send(body).await;
}

#[then(
    expr = "create-collection answer should be committed with a collection_id and the title {string}"
)]
fn committed_with(w: &mut MonitorWorld, title: String) {
    committed(w);
    let result = &w.collections.answer["result"];
    let id = result["collection_id"].as_str().expect("collection_id");
    assert!(filesquid_api::library::is_uuid_v4(id), "{id}");
    assert_eq!(result["title"], title.as_str());
}

#[then(expr = "create-collection answer should be committed")]
fn committed(w: &mut MonitorWorld) {
    let answer = &w.collections.answer;
    assert_eq!(w.collections.status, Some(StatusCode::OK), "{answer}");
    assert_eq!(answer["kind"], "committed", "{answer}");
    assert_eq!(
        answer["operation_id"],
        w.collections.body["envelope"]["operation_id"]
    );
}

#[then(expr = "create-collection library should gain exactly one committed change")]
fn one_change(w: &mut MonitorWorld) {
    let before = w.collections.commits_before;
    assert_eq!(w.collections.host().committed().len(), before + 1);
    assert_ne!(
        w.collections.host().revision(),
        w.collections.revision_before
    );
}

#[then(
    expr = "create-collection command should be journaled once as library.collection.create with opaque IDs only"
)]
fn journaled_once(w: &mut MonitorWorld) {
    let before = w.collections.commits_before;
    let committed = w.collections.host().committed();
    let new: Vec<_> = committed[before..].iter().collect();
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!(new[0].operation, OPERATION);
    for target in &new[0].target_ids {
        assert!(is_opaque(target), "{target}");
    }
    let text = serde_json::to_string(new[0]).expect("json");
    let title = w.collections.body["input"]["title"]
        .as_str()
        .unwrap_or_default();
    assert!(
        title.is_empty() || !text.contains(title),
        "no title: {text}"
    );
}

#[then(expr = "create-collection caller should receive one navigation.change event")]
fn one_change_event(w: &mut MonitorWorld) {
    let topics = w.collections.host().topics();
    let changes = topics.iter().filter(|t| *t == "navigation.change").count();
    assert_eq!(changes, 1, "{topics:?}");
}

#[then(expr = "create-collection answer should be the first outcome with no second collection")]
fn first_outcome(w: &mut MonitorWorld) {
    assert_eq!(w.collections.status, Some(StatusCode::OK));
    assert_eq!(w.collections.answer, w.collections.first);
    let commits = w.collections.commits;
    assert_eq!(w.collections.host().committed().len(), commits);
}

#[then(expr = "create-collection answer should be HTTP 409 with a conflict outcome")]
fn conflict(w: &mut MonitorWorld) {
    let answer = &w.collections.answer;
    assert_eq!(w.collections.status, Some(StatusCode::CONFLICT), "{answer}");
    assert_eq!(answer["kind"], "conflict", "{answer}");
}

#[then(expr = "create-collection library should be unchanged")]
fn unchanged(w: &mut MonitorWorld) {
    let before = w.collections.commits_before;
    assert_eq!(w.collections.host().committed().len(), before);
    assert_eq!(
        w.collections.host().revision(),
        w.collections.revision_before
    );
}

#[then(expr = "create-collection answer should be refused as {word}")]
fn refused_as(w: &mut MonitorWorld, code: String) {
    let answer = &w.collections.answer;
    assert_eq!(answer["code"], code.as_str(), "{answer}");
    assert_ne!(w.collections.status, Some(StatusCode::OK));
    unchanged(w);
}

#[then(expr = "create-collection answer should be refused as {word} {word}")]
fn refused_as_journaled(w: &mut MonitorWorld, code: String, journal_code: String) {
    refused_as(w, code);
    let refusals = w.collections.host().refusals();
    let last = refusals
        .iter()
        .rev()
        .find(|e| e.operation == OPERATION)
        .expect("the refusal");
    assert_eq!(last.error_code.as_deref(), Some(journal_code.as_str()));
}

#[then(expr = "create-collection answer should be HTTP 503 unavailable")]
fn unavailable(w: &mut MonitorWorld) {
    let answer = &w.collections.answer;
    assert_eq!(
        w.collections.status,
        Some(StatusCode::SERVICE_UNAVAILABLE),
        "{answer}"
    );
    assert_eq!(answer["code"], "unavailable");
}
