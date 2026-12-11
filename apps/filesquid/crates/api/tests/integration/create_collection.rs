//! Integration tests of the create-collection route (Task API-F2.32; API-S-019
//! **Create-collection route**) through the router: `POST /api/v1/libraries/collections` takes
//! exactly the command the default UI's first use sends and answers `{collection_id, title}`;
//! it is journaled once with opaque IDs only and announced by `navigation.change`; a stale
//! revision, a repeated operation ID, another scope, a malformed input, an unknown library and
//! a host without a library registry are answered as the SRS row says. The snapshot version
//! and its PROV-O activity, which the desktop's catalog commits, are tested in
//! `filesquid-desktop`'s `integration_library_routes`.

#[path = "../support/create_collection_fixture.rs"]
#[allow(dead_code)]
mod fixture;

use axum::http::StatusCode;
use filesquid_api::auth::{Action, DENIED_OPERATION};
use filesquid_api::journal::{is_opaque, Outcome};
use filesquid_api::route_actions;
use fixture::{command_body, CollectionHost, ROUTE, UNKNOWN_LIBRARY};
use serde_json::Value;

/// The journal operation of the command.
const OPERATION: &str = "library.collection.create";

#[test]
fn the_route_is_a_files_write_command() {
    let full = ROUTE.to_string();
    assert!(route_actions().contains(&(full, Action::WriteFiles)));
}

#[tokio::test]
async fn the_first_use_command_creates_a_collection_and_answers_its_id_and_title() {
    let mut host = CollectionHost::start();
    let before = host.committed().len();
    let body = host.body("untitled collection", "op-first-use", &host.revision());
    let (status, answer) = host.post(&body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["kind"], "committed", "{answer}");
    assert_eq!(answer["operation_id"], "op-first-use");
    let id = answer["result"]["collection_id"].as_str().expect("id");
    assert!(filesquid_api::library::is_uuid_v4(id), "{id}");
    assert_eq!(answer["result"]["title"], "untitled collection");
    let committed = host.committed();
    assert_eq!(committed.len(), before + 1, "one commit");
    let entry = committed.last().expect("the entry");
    assert_eq!(entry.operation, OPERATION);
    assert_eq!(entry.outcome, Outcome::Succeeded);
    assert!(entry.target_ids.contains(&id.to_string()));
    let text = serde_json::to_string(entry).expect("json");
    assert!(!text.contains("untitled"), "no title journaled: {text}");
    for target in &entry.target_ids {
        assert!(is_opaque(target), "{target}");
    }
    let changes = host.topics();
    assert_eq!(changes, ["navigation.change"], "one navigation.change");
}

#[tokio::test]
async fn a_repeated_operation_id_answers_the_first_outcome_with_no_second_collection() {
    let host = CollectionHost::start();
    let body = host.body("Drawings", "op-drawings", &host.revision());
    let (_, first) = host.post(&body).await;
    let commits = host.committed().len();
    let revision = host.revision();
    let (status, again) = host.post(&body).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again, first);
    assert_eq!(host.committed().len(), commits, "no second collection");
    assert_eq!(host.revision(), revision);
}

#[tokio::test]
async fn a_stale_revision_is_a_conflict_that_changes_nothing() {
    let host = CollectionHost::start();
    let stale = host.revision();
    let (status, _) = host
        .post(&host.body("Paintings", "op-paintings", &stale))
        .await;
    assert_eq!(status, StatusCode::OK);
    let commits = host.committed().len();
    let revision = host.revision();
    let (status, answer) = host.post(&host.body("Drawings", "op-late", &stale)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["kind"], "conflict", "{answer}");
    assert_eq!(answer["operation_id"], "op-late");
    assert_eq!(host.committed().len(), commits, "nothing committed");
    assert_eq!(host.revision(), revision, "nothing changed");
}

/// The code of an error answer.
fn code(answer: &Value) -> &str {
    answer["code"].as_str().unwrap_or_default()
}

#[tokio::test]
async fn another_scope_and_malformed_inputs_are_invalid_requests() {
    let host = CollectionHost::start();
    let library = host.library.as_str().to_string();
    let revision = host.revision();
    let long = "x".repeat(1025);
    let mut extra = host.body("Drawings", "op-extra", &revision);
    extra["input"]["folder_id"] = Value::String("f-1".into());
    let mut no_title = host.body("Drawings", "op-no-title", &revision);
    no_title["input"]
        .as_object_mut()
        .expect("input")
        .remove("title");
    let bodies = [
        host.body("", "op-blank", &revision),
        host.body("   ", "op-spaces", &revision),
        host.body(&long, "op-long", &revision),
        command_body(UNKNOWN_LIBRARY, &library, "Drawings", "op-scope", &revision),
        extra,
        no_title,
        Value::String("not a command".into()),
    ];
    let commits = host.committed().len();
    for body in &bodies {
        let (status, answer) = host.post(body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {answer}");
        assert_eq!(code(&answer), "invalid_request", "{body}: {answer}");
    }
    assert_eq!(host.committed().len(), commits, "nothing committed");
}

#[tokio::test]
async fn a_library_this_host_has_not_opened_is_not_found_and_journaled_once() {
    let host = CollectionHost::start();
    let body = command_body(
        UNKNOWN_LIBRARY,
        UNKNOWN_LIBRARY,
        "Drawings",
        "op-unknown",
        "1",
    );
    let (status, answer) = host.post(&body).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
    assert_eq!(code(&answer), "not_found");
    let refusals: Vec<_> = host
        .refusals()
        .into_iter()
        .filter(|e| e.operation == OPERATION)
        .collect();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].error_code.as_deref(), Some("library_not_found"));
    assert_eq!(refusals[0].outcome, Outcome::Failed);
    assert_eq!(refusals[0].operation_id.as_deref(), Some("op-unknown"));
    let text = serde_json::to_string(&refusals[0]).expect("json");
    assert!(!text.contains("Drawings"), "no title journaled: {text}");
}

#[tokio::test]
async fn a_host_without_a_library_registry_is_unavailable() {
    let host = CollectionHost::without_service();
    let body = command_body(UNKNOWN_LIBRARY, UNKNOWN_LIBRARY, "Drawings", "op-none", "1");
    let (status, answer) = host.post(&body).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{answer}");
    assert_eq!(code(&answer), "unavailable");
    assert_eq!(answer["retryable"], true);
}

#[tokio::test]
async fn the_route_needs_the_owners_credential() {
    let host = CollectionHost::start();
    let body = host.body("Drawings", "op-anonymous", &host.revision());
    let request = axum::http::Request::post(ROUTE)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .expect("request");
    let response = tower::ServiceExt::oneshot(filesquid_api::router(host.state.clone()), request)
        .await
        .expect("answer");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let denied = host
        .refusals()
        .into_iter()
        .filter(|e| e.operation == DENIED_OPERATION)
        .count();
    assert_eq!(denied, 1);
}

#[tokio::test]
async fn a_replay_under_another_title_answers_the_stored_title_not_the_new_one() {
    let host = CollectionHost::start();
    let revision = host.revision();
    let (_, first) = host
        .post(&host.body("Drawings", "op-replayed", &revision))
        .await;
    assert_eq!(first["result"]["title"], "Drawings");
    let commits = host.committed().len();
    let (status, replay) = host
        .post(&host.body("Paintings", "op-replayed", &revision))
        .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(
        replay, first,
        "the first outcome, with the title that was stored"
    );
    assert_eq!(host.committed().len(), commits, "no second collection");
}
