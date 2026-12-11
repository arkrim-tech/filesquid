//! A process-wide capture of every `tracing` event in one test binary (Task API-F2.31 review:
//! a thread-local subscriber misses the log lines the API writes on blocking threads, such as
//! the location chooser, the name reads and the journal writer).
//!
//! The capture is installed once, as the binary's global default, so it must be the only
//! global subscriber of the binary. Tests that run concurrently share it, so a test reads the
//! lines written since it began and checks them for values only it uses.

use std::sync::{Arc, Mutex, OnceLock};
use tracing_subscriber::layer::{Context, SubscriberExt as _};
use tracing_subscriber::Layer;

/// Every field of every `tracing` event of this process, one line per event.
#[derive(Clone, Default)]
pub struct GlobalLogs(Arc<Mutex<Vec<String>>>);

/// Writes each field of one event into one line.
struct LineVisitor<'a>(&'a mut String);

impl tracing::field::Visit for LineVisitor<'_> {
    /// Append `field=value` for one field.
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.push_str(&format!("{}={value:?} ", field.name()));
    }
}

impl<S: tracing::Subscriber> Layer<S> for GlobalLogs {
    /// Record one event as a line.
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        let mut line = String::new();
        event.record(&mut LineVisitor(&mut line));
        self.0.lock().expect("log lines").push(line);
    }
}

impl GlobalLogs {
    /// How many lines are recorded so far: the start mark of a test.
    pub fn mark(&self) -> usize {
        self.0.lock().expect("log lines").len()
    }

    /// The lines recorded since `mark`, joined by newlines.
    pub fn since(&self, mark: usize) -> String {
        let lines = self.0.lock().expect("log lines");
        lines.get(mark..).unwrap_or_default().join("\n")
    }
}

/// The binary's capture, installed as the global default on first use. Panics when another
/// global subscriber is already installed, since the capture would then see nothing.
pub fn global_logs() -> GlobalLogs {
    static LOGS: OnceLock<GlobalLogs> = OnceLock::new();
    LOGS.get_or_init(|| {
        let logs = GlobalLogs::default();
        let subscriber = tracing_subscriber::registry().with(logs.clone());
        if tracing::subscriber::set_global_default(subscriber).is_err() {
            panic!("another global subscriber is installed in this test binary");
        }
        tracing::callsite::rebuild_interest_cache();
        logs
    })
    .clone()
}

/// Write the line `probe=<probe>` from a blocking-pool thread, so a test can show that its
/// capture sees the threads the API logs on. Spawns a blocking task.
pub async fn log_probe_from_blocking_thread(probe: &'static str) {
    let written = tokio::task::spawn_blocking(move || {
        tracing::info!(probe, "a log line from a blocking thread");
    })
    .await;
    written.expect("the probe task ran");
}
