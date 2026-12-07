//! Progress of long tasks (installing, downloading, starting) and cooperative cancellation.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Metadata,
    Java,
    Libraries,
    Assets,
    Mods,
    Starting,
    Running,
}

/// A snapshot sent to the UI.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// What the progress belongs to, e.g. the instance id.
    pub task: String,
    pub stage: Stage,
    pub done: u64,
    pub total: u64,
    pub bytes: u64,
    pub bytes_total: u64,
}

pub type ProgressFn = Arc<dyn Fn(&Progress) + Send + Sync>;

/// Collects progress from many download tasks and forwards it, at most every 100 ms.
pub struct Reporter {
    task: String,
    sink: Option<ProgressFn>,
    stage: Mutex<Stage>,
    done: AtomicU64,
    total: AtomicU64,
    bytes: AtomicU64,
    bytes_total: AtomicU64,
    last: Mutex<Instant>,
}

impl Reporter {
    pub fn new(task: impl Into<String>, sink: Option<ProgressFn>) -> Arc<Self> {
        Arc::new(Self {
            task: task.into(),
            sink,
            stage: Mutex::new(Stage::Metadata),
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            bytes_total: AtomicU64::new(0),
            last: Mutex::new(Instant::now() - Duration::from_secs(1)),
        })
    }

    /// A reporter that reports to nobody.
    pub fn silent() -> Arc<Self> {
        Self::new("", None)
    }

    pub fn stage(&self, stage: Stage, total: u64, bytes_total: u64) {
        *self.stage.lock().unwrap() = stage;
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
        self.bytes.store(0, Ordering::Relaxed);
        self.bytes_total.store(bytes_total, Ordering::Relaxed);
        self.emit(true);
    }

    pub fn add_total(&self, items: u64, bytes: u64) {
        self.total.fetch_add(items, Ordering::Relaxed);
        self.bytes_total.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn add_bytes(&self, n: u64) {
        self.bytes.fetch_add(n, Ordering::Relaxed);
        self.emit(false);
    }

    pub fn item_done(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
        self.emit(false);
    }

    pub fn snapshot(&self) -> Progress {
        Progress {
            task: self.task.clone(),
            stage: *self.stage.lock().unwrap(),
            done: self.done.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            bytes_total: self.bytes_total.load(Ordering::Relaxed),
        }
    }

    pub fn emit(&self, force: bool) {
        let Some(sink) = &self.sink else { return };
        {
            let mut last = self.last.lock().unwrap();
            if !force && last.elapsed() < Duration::from_millis(100) {
                return;
            }
            *last = Instant::now();
        }
        sink(&self.snapshot());
    }
}

/// Cooperative cancellation: long tasks check it between steps.
#[derive(Clone, Default, Debug)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }
}
