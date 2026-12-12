//! The import worker of the desktop (Task DE-1.2; NFR-003, DE-S-014, DE-S-015): one thread
//! that runs import jobs one at a time, each from its plan: first the jobs the import route
//! queued, in the order queued (at most [`MAX_QUEUED_IMPORTS`] waiting; a full queue refuses
//! another), and, whenever none is queued, the unfinished jobs a quit or a crash left, paged
//! from the plans [`RECOVERY_PAGE`] at a time until every one was tried once this launch.
//! Setting the stop flag (quit) suspends the running job with its checkpoint and ends the
//! thread; the next launch tries every unfinished job again.
//!
//! The worker is also the `import` kind's [`JobRunner`] (Task DE-1.9, DE-S-020): a job resumed
//! through `POST /api/v1/jobs/{job}/resume` is queued like a new one. A job paused through the
//! job routes is never started, whether queued or found by the recovery: it waits for its
//! resume, with no refusal journaled, and so is a job that tried every file and waits for a
//! retry of a failed one (Task DE-1.8). A job found finished (cancelled while pending) has its
//! plan finished and its intent cleared.

use super::host::Build;
use super::items::SqliteJobItems;
use super::job::{close_finished, run_import_job, ImportContext};
use super::plans::SqliteImportPlans;
use super::space::VolumeSpace;
use crate::HostFiles;
use filesquid_api::jobs::{Job, JobError, JobRunner, JobState, Jobs};
use filesquid_api::journal::{JournalEntry, Level, Outcome};
use filesquid_api::journal_writer::JournalSender;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Most import jobs waiting at once.
pub const MAX_QUEUED_IMPORTS: usize = 64;

/// Unfinished jobs read from the plans at a time.
pub const RECOVERY_PAGE: usize = 64;

/// Failed reads of the plans after which this launch stops looking for unfinished jobs.
const MAX_RECOVERY_FAILURES: u32 = 5;

/// Most job IDs remembered as run this launch, so recovery does not run a queued job again.
const MAX_RUN_IDS: usize = 100_000;

/// Journal operation of an import job that could not run.
pub const IMPORT_JOB_OPERATION: &str = "import.job";

/// How often the idle worker checks the stop flag.
const POLL: Duration = Duration::from_millis(100);

/// What the worker runs jobs with.
pub struct ImportServices {
    /// The job service.
    pub jobs: Jobs,
    /// The file service the libraries are open in.
    pub files: HostFiles,
    /// The library index each imported file is registered in.
    pub index: Arc<dyn super::index::ImportIndex>,
    /// Each job's plan.
    pub plans: Arc<SqliteImportPlans>,
    /// Each job's per-file progress (Task DE-1.8).
    pub items: Arc<SqliteJobItems>,
    /// The host's journal.
    pub journal: JournalSender,
    /// This FileSquid build.
    pub build: Build,
    /// Who imports.
    pub actor: String,
    /// The folder whose volume holds the destination's staging.
    pub staging_dir: PathBuf,
    /// Reads the free space and capacity of that volume: `HostVolume` in a host (Task
    /// DE-F3.7).
    pub volume: Arc<dyn VolumeSpace>,
    /// Set at quit.
    pub stop: Arc<AtomicBool>,
    /// The first retry's wait.
    pub retry_unit: Duration,
    /// Whether to run the unfinished jobs a quit or a crash left: true once the launch
    /// released the leases of crashed runs, so none is refused as still leased.
    pub recover: bool,
}

/// Where this launch's recovery stands, as [`ImportWorker`] shares it with its thread.
const RECOVERY_RUNNING: u8 = 0;
/// Every unfinished job was tried once.
const RECOVERY_FINISHED: u8 = 1;
/// The recovery stopped looking after `MAX_RECOVERY_FAILURES` failed reads.
const RECOVERY_GAVE_UP: u8 = 2;

/// The import worker: its queue, its thread, and where its launch recovery stands.
pub struct ImportWorker {
    sender: SyncSender<Queued>,
    thread: Mutex<Option<JoinHandle<()>>>,
    recovery: Arc<AtomicU8>,
}

impl std::fmt::Debug for ImportWorker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportWorker").finish_non_exhaustive()
    }
}

/// A job the import route queued: its ID and its source identity, so a job whose plan is
/// missing can still be failed.
struct Queued {
    id: String,
    source: String,
}

impl ImportWorker {
    /// Start the worker thread over `services`, with its own current-thread runtime. Starts a
    /// thread; the thread looks for unfinished jobs as soon as it is idle.
    ///
    /// # Errors
    /// No runtime or no thread could be started; no job is queued then.
    pub fn spawn(services: ImportServices) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|err| format!("the import worker's runtime could not be built: {err}"))?;
        let (sender, receiver) = sync_channel(MAX_QUEUED_IMPORTS);
        let start = match services.recover {
            true => RECOVERY_RUNNING,
            false => RECOVERY_FINISHED,
        };
        let recovery = Arc::new(AtomicU8::new(start));
        let shared = recovery.clone();
        let thread = std::thread::Builder::new()
            .name("filesquid-import".into())
            .spawn(move || worker_loop(&services, &runtime, &receiver, &shared))
            .map_err(|err| format!("the import worker could not be started: {err}"))?;
        Ok(Self {
            sender,
            thread: Mutex::new(Some(thread)),
            recovery,
        })
    }

    /// Whether this launch's recovery of unfinished jobs has finished: every unfinished job
    /// was tried once (a job paused, or waiting for the retry of a failed file, is tried and
    /// left as it is). Always true for a worker that does not recover; never true for a
    /// recovery that gave up ([`ImportWorker::recovery_gave_up`]). It lets a caller wait on
    /// the recovery's end rather than for a fixed time (Task DE-F3.5).
    pub fn recovery_finished(&self) -> bool {
        self.recovery.load(Ordering::SeqCst) == RECOVERY_FINISHED
    }

    /// Whether this launch's recovery stopped looking after `MAX_RECOVERY_FAILURES` (5)
    /// failed reads of the plans, without trying every unfinished job (each failed read is
    /// journaled as `recovery_unavailable`).
    pub fn recovery_gave_up(&self) -> bool {
        self.recovery.load(Ordering::SeqCst) == RECOVERY_GAVE_UP
    }

    /// Queue the import job `job_id`, whose source identity is `source`.
    ///
    /// # Errors
    /// `queue_full` when [`MAX_QUEUED_IMPORTS`] jobs wait; `unavailable` when the worker ended.
    pub fn enqueue(&self, job_id: &str, source: &str) -> Result<(), &'static str> {
        let queued = Queued {
            id: job_id.to_string(),
            source: source.to_string(),
        };
        match self.sender.try_send(queued) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err("queue_full"),
            Err(TrySendError::Disconnected(_)) => Err("unavailable"),
        }
    }

    /// Queue the resumed job `job`, as [`ImportWorker::enqueue`] does.
    fn queue_resumed(&self, job: &Job) -> Result<(), JobError> {
        self.enqueue(&job.id, &job.source)
            .map_err(|code| JobError::Unavailable(code.to_string()))
    }

    /// Wait, at most `limit`, for the thread to end after the stop flag was set. A thread
    /// still running then is logged and left to end with the process.
    pub fn wait(&self, limit: Duration) {
        let handle = self.thread.lock().ok().and_then(|mut slot| slot.take());
        let Some(handle) = handle else {
            return;
        };
        let deadline = Instant::now() + limit;
        while !handle.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        if !handle.is_finished() || handle.join().is_err() {
            tracing::warn!(
                operation = IMPORT_JOB_OPERATION,
                error_code = "stop_timeout",
                "the import worker did not stop in time"
            );
        }
    }
}

impl JobRunner for ImportWorker {
    /// Queue the resumed import job `job` on the worker; a full queue or an ended worker
    /// leaves it pending for the next launch.
    fn resume(&self, job: &Job) -> Result<(), JobError> {
        self.queue_resumed(job)
    }
}

/// The recovery of one launch: where the paging stands, how often it failed, whether it gave
/// up, and the jobs already run.
#[derive(Default)]
struct Recovery {
    after: Option<String>,
    done: bool,
    gave_up: bool,
    failures: u32,
    ran: HashSet<String>,
}

impl Recovery {
    /// Where this recovery stands, as the worker shares it. Pure.
    fn stage(&self) -> u8 {
        match (self.done, self.gave_up) {
            (false, _) => RECOVERY_RUNNING,
            (true, false) => RECOVERY_FINISHED,
            (true, true) => RECOVERY_GAVE_UP,
        }
    }

    /// Remember that `job_id` ran this launch (up to [`MAX_RUN_IDS`]).
    fn note_ran(&mut self, job_id: &str) {
        if self.ran.len() < MAX_RUN_IDS {
            self.ran.insert(job_id.to_string());
        }
    }
}

/// Run queued jobs, and unfinished ones whenever none is queued, until the stop flag is set
/// or the queue closes; share in `stage` where the recovery stands.
fn worker_loop(
    services: &ImportServices,
    runtime: &tokio::runtime::Runtime,
    receiver: &Receiver<Queued>,
    stage: &AtomicU8,
) {
    let mut recovery = Recovery {
        done: !services.recover,
        ..Recovery::default()
    };
    while !services.stop.load(Ordering::SeqCst) {
        match receiver.recv_timeout(POLL) {
            Ok(queued) => {
                recovery.note_ran(&queued.id);
                run_one(services, runtime, &queued.id, Some(&queued.source));
            }
            Err(RecvTimeoutError::Timeout) => recover_page(services, runtime, &mut recovery),
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if recovery.done {
            stage.store(recovery.stage(), Ordering::SeqCst);
        }
    }
}

/// Run the next page of unfinished jobs not run yet this launch; a failed read of the plans
/// is journaled, and after [`MAX_RECOVERY_FAILURES`] this launch stops looking.
fn recover_page(
    services: &ImportServices,
    runtime: &tokio::runtime::Runtime,
    recovery: &mut Recovery,
) {
    if recovery.done {
        return;
    }
    let page = match services
        .plans
        .unfinished_after(recovery.after.as_deref(), RECOVERY_PAGE)
    {
        Ok(page) => page,
        Err(_) => {
            recovery.failures += 1;
            recovery.done = recovery.failures >= MAX_RECOVERY_FAILURES;
            recovery.gave_up = recovery.done;
            return journal_failure(services, None, "recovery_unavailable");
        }
    };
    recovery.done = page.is_empty();
    recovery.after = page.last().cloned().or(recovery.after.take());
    for job_id in page {
        if services.stop.load(Ordering::SeqCst) {
            return;
        }
        if !recovery.ran.contains(&job_id) {
            recovery.note_ran(&job_id);
            run_one(services, runtime, &job_id, None);
        }
    }
}

/// Run the job `job_id` from its plan; a job without a plan is failed (when its `source`
/// is known) and journaled, a paused job is left for its resume, a finished one is closed
/// out, and a job that cannot run is journaled with its code only.
fn run_one(
    services: &ImportServices,
    runtime: &tokio::runtime::Runtime,
    job_id: &str,
    source: Option<&str>,
) {
    let plan = match services.plans.load(job_id) {
        Ok(Some(plan)) => plan,
        Ok(None) => return fail_without_plan(services, job_id, source),
        Err(_) => return journal_failure(services, Some(job_id), "unavailable"),
    };
    let context = ImportContext {
        jobs: &services.jobs,
        files: &services.files,
        index: services.index.as_ref(),
        plans: &services.plans,
        items: &services.items,
        journal: &services.journal,
        build: &services.build,
        actor: &services.actor,
        staging_dir: &services.staging_dir,
        volume: services.volume.as_ref(),
        stop: &services.stop,
        retry_unit: services.retry_unit,
    };
    match services.jobs.job(job_id) {
        Ok(job) if job.state.is_finished() => return close_finished(&context, &job, &plan),
        Ok(job) if job.is_paused() || waits_for_retry(services, &job) => return,
        _ => {}
    }
    let Err(err) = runtime.block_on(run_import_job(&context, job_id, &plan)) else {
        return;
    };
    journal_failure(services, Some(job_id), err.error_code());
    let finished = matches!(
        err,
        JobError::NotFound | JobError::SourceChanged | JobError::Conflict("job_finished")
    );
    if finished && services.plans.finish(job_id).is_err() {
        journal_failure(services, Some(job_id), "unavailable");
    }
}

/// Whether `job` tried every file of its manifest and waits for a retry of a failed one: it is
/// pending, its checkpoint is at its end, no file is queued and one failed (Task DE-1.8). A job
/// whose last checkpoint was kept just before a crash, with no failed file, is not waiting: it
/// runs, and completes. Reads the items store; a failed read counts as not waiting, so the job
/// runs.
fn waits_for_retry(services: &ImportServices, job: &Job) -> bool {
    let at_end = job.total.is_some_and(|total| {
        super::job::checkpoint_next(job.checkpoint.as_deref()) as u64 >= total
    });
    let nothing_queued = || {
        services
            .items
            .waiting(&job.id)
            .is_ok_and(|waiting| waiting.is_empty())
    };
    let one_failed = || services.items.has_failed(&job.id).unwrap_or(false);
    job.state == JobState::Pending && at_end && nothing_queued() && one_failed()
}

/// Fail the job `job_id`, whose plan is missing, so it is not tried at every launch: start it
/// against its `source` and fail it with `plan_missing`; journal the failure either way.
fn fail_without_plan(services: &ImportServices, job_id: &str, source: Option<&str>) {
    let failed = source
        .ok_or(JobError::NotFound)
        .and_then(|source| services.jobs.start(job_id, source))
        .and_then(|running| running.fail("plan_missing"));
    if failed.is_err() {
        tracing::warn!(
            operation = IMPORT_JOB_OPERATION,
            job_id,
            error_code = "plan_missing",
            "an import job without a plan could not be failed"
        );
    }
    journal_failure(services, Some(job_id), "plan_missing");
}

/// Journal an import job that could not run.
fn journal_failure(services: &ImportServices, job_id: Option<&str>, code: &str) {
    let mut entry = JournalEntry::new(IMPORT_JOB_OPERATION, Outcome::Failed)
        .level(Level::Warn)
        .actor(services.actor.as_str())
        .error_code(code);
    if let Some(job_id) = job_id {
        entry = entry.target(job_id);
    }
    services.journal.send(entry);
}
