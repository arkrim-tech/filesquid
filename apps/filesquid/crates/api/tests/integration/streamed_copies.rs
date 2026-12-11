//! Integration tests of Task API-F2.26 (API-S-011, NFR-003, OCFL-S-026) through the router,
//! against a real OCFL storage root and a staging area on the local filesystem: a copy of a
//! file above the former 64 MiB bound streams through bounded ranged reads and writes and has
//! its source's SHA-256 and size; its staged bytes go to the staging area on disk, which is
//! empty afterwards; the library's write lock is held for the commit only, so another write
//! completes while a copy is staging; and a source that moved on, changed or cannot be read
//! fails with nothing committed and nothing left staged. The copy above 512 MiB and its
//! memory bound are in `integration_streamed_copy_large`, which runs alone in its binary.

#[path = "../support/files_fixture.rs"]
mod files_fixture;

#[path = "../support/copy_fixture.rs"]
mod copy_fixture;

use axum::http::{Method, StatusCode};
use copy_fixture::{
    content_file, copy, copy_input, import_source, object_count, staged_files, stored, Fill,
    MAX_READ, MAX_WRITE, MIB,
};
use files_fixture::{command_body, digest, operation_id, pattern, Answer, FilesRig, LIBRARY};
use filesquid_api::journal::Outcome;
use serde_json::json;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A source above the former copy bound: 65 MiB.
const ABOVE_FORMER_BOUND: u64 = 65 * MIB;

/// A source of more than one ranged read: 9 MiB.
const TWO_READS: u64 = 9 * MIB;

/// The longest a test waits for the other side of a hand-over.
const HAND_OVER: Duration = Duration::from_secs(30);

/// Assert `answer` is the typed error `code` with `status`.
fn assert_error(answer: &Answer, status: u16, code: &str) {
    assert_eq!(answer.status.as_u16(), status, "{:?}", answer.json());
    assert_eq!(answer.json()["code"], code, "{:?}", answer.json());
}

/// Assert a refused copy of `rig` committed nothing beyond `objects` objects, left nothing
/// staged and was journaled once as failed.
fn assert_nothing_copied(rig: &FilesRig, objects: usize) {
    assert_eq!(object_count(rig), objects, "no object was committed");
    assert_eq!(staged_files(rig), Vec::<std::path::PathBuf>::new());
    let journaled = rig.journaled("file.copy");
    assert_eq!(journaled.len(), 1, "journaled once");
    assert_eq!(journaled[0].outcome, Outcome::Failed);
}

/// Run `change` once, at the next read of `rig`'s root that answers at least 1 MiB: the
/// first chunk of a stored original, which only a copy reads here.
fn at_first_chunk(rig: &FilesRig, change: impl Fn() + Send + Sync + 'static) {
    let root = rig.root.clone();
    let before = root.chunk_reads();
    let done = AtomicBool::new(false);
    rig.root.on_read(Box::new(move || {
        if root.chunk_reads() > before && !done.swap(true, Ordering::SeqCst) {
            change();
        }
    }));
}

#[tokio::test]
async fn a_copy_above_64_mib_streams_in_bounded_reads_and_writes() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "film.mov", ABOVE_FORMER_BOUND, Fill::Pattern).await;
    let staged_before = rig.api_staging.written();
    let answer = copy(&rig, &source.file_id).await;
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    let result = answer.result();
    let copy_id = result["file_id"].as_str().expect("copy id");
    assert_ne!(copy_id, source.file_id, "a new FileId");
    assert_eq!(result["version"], "v1");
    assert_eq!(result["source"], format!("urn:uuid:{}@v1", source.file_id));
    let copied = stored(&rig, copy_id).await;
    assert_eq!(copied.sha256, source.sha256, "the source's SHA-256");
    assert_eq!(copied.size, ABOVE_FORMER_BOUND, "the source's size");
    assert_eq!(stored(&rig, &source.file_id).await.sha256, source.sha256);
    assert!(
        rig.root.largest_read() <= MAX_READ,
        "a read of {} bytes",
        rig.root.largest_read()
    );
    for backend in [&rig.root, &rig.api_staging] {
        assert!(
            backend.largest_write() <= MAX_WRITE,
            "a write of {} bytes",
            backend.largest_write()
        );
    }
    let staged = rig.api_staging.written() - staged_before;
    assert!(
        staged >= ABOVE_FORMER_BOUND,
        "{staged} bytes were staged on disk"
    );
    assert_eq!(staged_files(&rig), Vec::<std::path::PathBuf>::new());
}

#[tokio::test]
async fn a_small_copy_is_streamed_too_and_cites_its_content() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "notes.txt", MIB, Fill::Pattern).await;
    assert_eq!(source.sha256, digest(&pattern(MIB as usize)));
    let answer = copy(&rig, &source.file_id).await;
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    let copy_id = answer.result()["file_id"].as_str().expect("id").to_string();
    let copied = stored(&rig, &copy_id).await;
    assert_eq!(copied.sha256, source.sha256);
    assert_eq!(copied.size, MIB);
    let facts = rig
        .get(&format!(
            "/api/v1/files/facts?library_id={LIBRARY}&file_id={copy_id}"
        ))
        .await;
    assert_eq!(facts.status, StatusCode::OK, "{:?}", facts.json());
    let text = facts.json().to_string();
    assert!(
        text.contains(&source.sha256),
        "the record cites the content"
    );
}

#[tokio::test]
async fn an_empty_file_is_copied_too() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "empty.txt", 0, Fill::Pattern).await;
    let answer = copy(&rig, &source.file_id).await;
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    let copy_id = answer.result()["file_id"].as_str().expect("id").to_string();
    let copied = stored(&rig, &copy_id).await;
    assert_eq!(copied.sha256, digest(b""));
    assert_eq!(copied.size, 0);
    assert_eq!(staged_files(&rig), Vec::<std::path::PathBuf>::new());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_write_completes_while_a_copy_stages_and_the_stale_copy_is_refused() {
    let rig = Arc::new(FilesRig::new().await);
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let objects = object_count(&rig);
    let (staging, staging_seen) = mpsc::channel::<()>();
    let (renamed, renamed_seen) = mpsc::channel::<()>();
    let hand_over = Mutex::new((staging, renamed_seen));
    at_first_chunk(&rig, move || {
        let (staging, renamed_seen) = &*hand_over.lock().expect("hand-over");
        staging.send(()).expect("the test waits for the stage");
        renamed_seen
            .recv_timeout(HAND_OVER)
            .expect("the rename completes while the copy is staging");
    });
    let copying = {
        let (rig, file_id) = (rig.clone(), source.file_id.clone());
        tokio::spawn(async move { copy(&rig, &file_id).await })
    };
    let waiting = tokio::task::spawn_blocking(move || staging_seen.recv_timeout(HAND_OVER));
    waiting
        .await
        .expect("joined")
        .expect("the copy reached its stage");
    let rename = json!({
        "library_id": LIBRARY, "file_id": source.file_id, "display_name": "Final cut.mov"
    });
    let rename = rig.command("/api/v1/files/renames", rename);
    let answer = tokio::time::timeout(HAND_OVER, rename)
        .await
        .expect("the write lock is free while a copy is staging");
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    renamed.send(()).expect("the copy waits for the rename");
    let refused = copying.await.expect("joined");
    assert_error(&refused, 409, "conflict");
    assert_nothing_copied(&rig, objects);
}

#[tokio::test]
async fn a_source_that_changes_while_it_is_read_fails_with_nothing_staged() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let objects = object_count(&rig);
    let content = content_file(&rig, TWO_READS);
    at_first_chunk(&rig, move || {
        std::fs::remove_file(&content).expect("remove the stored content");
        std::fs::write(&content, vec![7u8; TWO_READS as usize]).expect("other content");
    });
    let refused = copy(&rig, &source.file_id).await;
    assert_error(&refused, 409, "conflict");
    let message = refused.json()["message"].to_string();
    assert!(message.contains("source_changed"), "{message}");
    assert_nothing_copied(&rig, objects);
}

#[tokio::test]
async fn a_source_that_cannot_be_read_fails_with_nothing_staged() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let objects = object_count(&rig);
    let content = content_file(&rig, TWO_READS);
    at_first_chunk(&rig, move || {
        std::fs::remove_file(&content).expect("remove the stored content");
    });
    let refused = copy(&rig, &source.file_id).await;
    assert_error(&refused, 409, "conflict");
    let message = refused.json()["message"].to_string();
    assert!(message.contains("source_unreadable"), "{message}");
    assert_nothing_copied(&rig, objects);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_retry_while_the_copy_stages_is_refused_and_leaves_its_stage_alone() {
    let rig = Arc::new(FilesRig::new().await);
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let input = copy_input(&source.file_id);
    let revision = rig.revision_of(&input).await;
    let body = command_body(&input, &operation_id(), &revision);
    let (staging, staging_seen) = mpsc::channel::<()>();
    let (retried, retried_seen) = mpsc::channel::<()>();
    let hand_over = Mutex::new((staging, retried_seen));
    at_first_chunk(&rig, move || {
        let (staging, retried_seen) = &*hand_over.lock().expect("hand-over");
        staging.send(()).expect("the test waits for the stage");
        retried_seen
            .recv_timeout(HAND_OVER)
            .expect("the retry is answered while the copy is staging");
    });
    let first = {
        let (rig, body) = (rig.clone(), body.clone());
        tokio::spawn(async move {
            rig.send_command(Method::POST, "/api/v1/files/copies", &body)
                .await
        })
    };
    let waiting = tokio::task::spawn_blocking(move || staging_seen.recv_timeout(HAND_OVER));
    waiting
        .await
        .expect("joined")
        .expect("the copy reached its stage");
    let retry = rig.send_command(Method::POST, "/api/v1/files/copies", &body);
    let retry = tokio::time::timeout(HAND_OVER, retry)
        .await
        .expect("the retry is answered at once");
    assert_error(&retry, 409, "conflict");
    let message = retry.json()["message"].to_string();
    assert!(message.contains("still running"), "{message}");
    retried.send(()).expect("the copy waits for the retry");
    let answer = first.await.expect("joined");
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    let copy_id = answer.result()["file_id"].as_str().expect("id").to_string();
    assert_eq!(stored(&rig, &copy_id).await.sha256, source.sha256);
    assert_eq!(staged_files(&rig), Vec::<std::path::PathBuf>::new());
    let replay = rig
        .send_command(Method::POST, "/api/v1/files/copies", &body)
        .await;
    assert_eq!(
        replay.result()["file_id"],
        copy_id.as_str(),
        "the same copy once"
    );
}

/// The most polls [`wait_until_unstaged`] makes, 50 ms apart (AGENTS.md §22).
const MAX_UNSTAGED_POLLS: usize = 200;

/// Wait (at most [`MAX_UNSTAGED_POLLS`] polls) until `rig`'s staging area on disk holds no
/// staged file, and answer what it still holds.
async fn wait_until_unstaged(rig: &FilesRig) -> Vec<std::path::PathBuf> {
    for _ in 0..MAX_UNSTAGED_POLLS {
        if staged_files(rig).is_empty() {
            return Vec::new();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    staged_files(rig)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_dropped_after_its_stage_leaves_nothing_staged() {
    let rig = Arc::new(FilesRig::new().await);
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let objects = object_count(&rig);
    let root = rig.root.clone();
    let chunks = root.chunk_reads();
    let (staged, staged_seen) = mpsc::channel::<()>();
    let (dropped, dropped_seen) = mpsc::channel::<()>();
    let hand_over = Mutex::new((staged, dropped_seen));
    let fired = AtomicBool::new(false);
    let mark = AtomicU64::new(u64::MAX);
    // Two passes of two chunks each; the first head read after the last chunk is the size
    // check that follows the stage.
    rig.root.on_read(Box::new(move || {
        let last_chunk = root.chunk_reads() >= chunks + 4;
        let now = root.content_heads();
        if last_chunk && mark.load(Ordering::SeqCst) == u64::MAX {
            mark.store(now, Ordering::SeqCst);
        }
        let after_stage = last_chunk && now > mark.load(Ordering::SeqCst);
        if after_stage && !fired.swap(true, Ordering::SeqCst) {
            let (staged, dropped_seen) = &*hand_over.lock().expect("hand-over");
            staged.send(()).expect("the test waits for the stage");
            dropped_seen
                .recv_timeout(HAND_OVER)
                .expect("the test drops the copy");
        }
    }));
    let copying = {
        let (rig, file_id) = (rig.clone(), source.file_id.clone());
        tokio::spawn(async move { copy(&rig, &file_id).await })
    };
    let waiting = tokio::task::spawn_blocking(move || staged_seen.recv_timeout(HAND_OVER));
    waiting
        .await
        .expect("joined")
        .expect("the copy staged its source");
    assert!(
        !staged_files(&rig).is_empty(),
        "the copy had staged its bytes"
    );
    copying.abort();
    dropped.send(()).expect("the copy waits to be dropped");
    assert!(copying.await.expect_err("dropped").is_cancelled());
    assert_eq!(
        wait_until_unstaged(&rig).await,
        Vec::<std::path::PathBuf>::new()
    );
    assert_eq!(object_count(&rig), objects, "no object was committed");
}

/// The `head` calls the OCFL module's streamed stage makes of its source itself
/// (OCFL-S-026): the copy adds none of its own.
const STAGE_HEADS: u64 = 3;

#[tokio::test]
async fn a_copy_reads_its_source_only_through_the_stage() {
    let rig = FilesRig::new().await;
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    let heads = rig.root.large_heads();
    let answer = copy(&rig, &source.file_id).await;
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.json());
    assert_eq!(
        rig.root.large_heads() - heads,
        STAGE_HEADS,
        "the copy adds no head of the source, which hashes it whole on the filesystem backend"
    );
    let copy_id = answer.result()["file_id"].as_str().expect("id").to_string();
    assert_eq!(stored(&rig, &copy_id).await.sha256, source.sha256);
}

/// How often [`a_retry_right_after_a_dropped_copy_keeps_its_own_stage`] repeats the race.
const RETRY_RACES: usize = 3;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_retry_right_after_a_dropped_copy_keeps_its_own_stage() {
    let rig = Arc::new(FilesRig::new().await);
    let source = import_source(&rig, "film.mov", TWO_READS, Fill::Pattern).await;
    for race in 0..RETRY_RACES {
        let reserved = format!("7a1b2c3d-4e5f-4a6b-8c7d-{race:012x}");
        drop_after_stage(&rig, &source.file_id, &reserved).await;
        let request = reserved_copy(&source.file_id, &reserved);
        let retried = rig.service.copy(request, "owner", "v1").await;
        let retried = retried.expect("the retry commits its own copy");
        assert_eq!(retried.view.file_id, reserved, "the reserved file");
        assert_eq!(stored(&rig, &reserved).await.sha256, source.sha256);
        assert_eq!(
            wait_until_unstaged(&rig).await,
            Vec::<std::path::PathBuf>::new()
        );
    }
}

/// A copy of `file_id` into the reserved file `reserved`, as the route builds it. Pure.
fn reserved_copy(file_id: &str, reserved: &str) -> filesquid_api::files::copy::CopyRequest {
    filesquid_api::files::copy::CopyRequest {
        library_id: LIBRARY.to_string(),
        file_id: file_id.to_string(),
        message: None,
        collection_id: None,
        folder: None,
        reserved_file_id: Some(reserved.to_string()),
    }
}

/// Start a copy of `file_id` into `reserved` through the service and drop it right after its
/// stage, before its commit.
async fn drop_after_stage(rig: &Arc<FilesRig>, file_id: &str, reserved: &str) {
    let root = rig.root.clone();
    let chunks = root.chunk_reads();
    let (staged, staged_seen) = mpsc::channel::<()>();
    let (dropped, dropped_seen) = mpsc::channel::<()>();
    let hand_over = Mutex::new((staged, dropped_seen));
    let (fired, mark) = (AtomicBool::new(false), AtomicU64::new(u64::MAX));
    // Two passes of two chunks each; the first root read after the last chunk follows the stage.
    rig.root.on_read(Box::new(move || {
        let last_chunk = root.chunk_reads() >= chunks + 4;
        if last_chunk && mark.load(Ordering::SeqCst) == u64::MAX {
            mark.store(root.reads(), Ordering::SeqCst);
        }
        let after_stage = last_chunk && root.reads() > mark.load(Ordering::SeqCst);
        if after_stage && !fired.swap(true, Ordering::SeqCst) {
            let (staged, dropped_seen) = &*hand_over.lock().expect("hand-over");
            staged.send(()).expect("the test waits for the stage");
            dropped_seen
                .recv_timeout(HAND_OVER)
                .expect("the test drops the copy");
        }
    }));
    let copying = {
        let (rig, request) = (rig.clone(), reserved_copy(file_id, reserved));
        tokio::spawn(async move { rig.service.copy(request, "owner", "v1").await })
    };
    let waiting = tokio::task::spawn_blocking(move || staged_seen.recv_timeout(HAND_OVER));
    waiting
        .await
        .expect("joined")
        .expect("the copy staged its source");
    copying.abort();
    dropped.send(()).expect("the copy waits to be dropped");
    assert!(copying.await.expect_err("dropped").is_cancelled());
    rig.root.on_read(Box::new(|| {}));
}

#[test]
fn the_engine_bounds_are_the_bounds_the_copy_promises() {
    assert_eq!(
        filesquid_ocfl::storage::MAX_CHUNK_BYTES,
        MAX_READ,
        "8 MiB reads"
    );
    assert_eq!(
        filesquid_ocfl::storage::MAX_PART_BYTES,
        MAX_WRITE,
        "64 MiB parts"
    );
}

/// A source whose copy writes one full 64 MiB part before its last ranged read: 72 MiB.
const PAST_ONE_PART: u64 = 72 * MIB;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_dropped_while_it_streams_leaves_no_upload_behind() {
    let rig = Arc::new(FilesRig::new().await);
    let source = import_source(&rig, "film.mov", PAST_ONE_PART, Fill::Pattern).await;
    let objects = object_count(&rig);
    let (root, before) = (rig.root.clone(), rig.root.chunk_reads());
    let (streaming, streaming_seen) = mpsc::channel::<()>();
    let (dropped, dropped_seen) = mpsc::channel::<()>();
    let hand_over = Mutex::new((streaming, dropped_seen));
    let fired = AtomicBool::new(false);
    // The hash pass reads 9 chunks; the copy pass writes its first part after its 8th.
    rig.root.on_read(Box::new(move || {
        if root.chunk_reads() >= before + 18 && !fired.swap(true, Ordering::SeqCst) {
            let (streaming, dropped_seen) = &*hand_over.lock().expect("hand-over");
            streaming.send(()).expect("the test waits for the stream");
            dropped_seen
                .recv_timeout(HAND_OVER)
                .expect("the test drops the copy");
        }
    }));
    let copying = {
        let (rig, file_id) = (rig.clone(), source.file_id.clone());
        tokio::spawn(async move { copy(&rig, &file_id).await })
    };
    let waiting = tokio::task::spawn_blocking(move || streaming_seen.recv_timeout(HAND_OVER));
    waiting
        .await
        .expect("joined")
        .expect("the copy wrote its first part");
    assert!(
        !staged_files(&rig).is_empty(),
        "the copy had an upload open"
    );
    copying.abort();
    dropped.send(()).expect("the copy waits to be dropped");
    assert!(copying.await.expect_err("dropped").is_cancelled());
    assert_eq!(
        wait_until_unstaged(&rig).await,
        Vec::<std::path::PathBuf>::new()
    );
    assert_eq!(object_count(&rig), objects, "no object was committed");
}

/// A waker that unparks the thread that polls, for [`block_on`].
struct Unpark(std::thread::Thread);

impl std::task::Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// The most times [`block_on`] polls one future (AGENTS.md §22).
const MAX_POLLS: usize = 1_000_000;

/// Run `future` to its end on this thread with no Tokio runtime, as a host with another
/// executor would.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let waker = std::task::Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    for _ in 0..MAX_POLLS {
        if let std::task::Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::park_timeout(Duration::from_millis(10));
    }
    panic!("the future did not end within {MAX_POLLS} polls");
}

#[test]
fn a_copy_runs_on_a_host_without_a_tokio_runtime() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let (rig, source) = runtime.block_on(async {
        let rig = FilesRig::new().await;
        let source = import_source(&rig, "notes.txt", MIB, Fill::Pattern).await;
        (rig, source)
    });
    let request = reserved_copy(&source.file_id, "7a1b2c3d-4e5f-4a6b-8c7d-0000000000ff");
    let copied = std::thread::scope(|scope| {
        let worker = scope.spawn(|| block_on(rig.service.copy(request, "owner", "v1")));
        worker.join().expect("the copy did not panic")
    });
    let copied = copied.expect("the copy commits");
    let stored = runtime.block_on(stored(&rig, &copied.view.file_id));
    assert_eq!(stored.sha256, source.sha256);
    drop(rig);
}
