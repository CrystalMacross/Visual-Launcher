//! Paralleler Scan-Orchestrator: ein Walker-Thread, N Worker-Threads, ein Koordinator,
//! der Zähler führt und Ereignisse an die Oberfläche meldet. Abbrechen und Pausieren
//! werden über Atomics gesteuert.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, bounded, unbounded};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::engine::{Engine, FileOutcome, FileStatus};
use crate::journal::now_ts;
use crate::types::{Detection, ScanKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStage {
    /// Laufende Prozesse und Autostart-Programme
    Startup,
    /// Dateisystem
    Files,
}

impl ScanStage {
    pub fn label(self) -> &'static str {
        match self {
            ScanStage::Startup => "Prozesse & Autostart",
            ScanStage::Files => "Dateisystem",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub kind: ScanKind,
    /// Ordner (rekursiv) oder einzelne Dateien.
    pub roots: Vec<PathBuf>,
    /// Zusätzliche Dateien, die zuerst geprüft werden (Prozess-Abbilder, Autostart).
    pub extra_files: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ScanProgress {
    pub stage: ScanStage,
    /// Bearbeitete Einträge (gescannt + übersprungen).
    pub files_done: u64,
    pub files_scanned: u64,
    pub files_discovered: u64,
    pub bytes_scanned: u64,
    /// Dateien mit mindestens einem Fund.
    pub threats: u64,
    pub errors: u64,
    pub current: Option<PathBuf>,
    pub elapsed: Duration,
    pub discovery_done: bool,
    pub paused: bool,
}

impl ScanProgress {
    /// Fortschritt 0..1; erst bekannt, wenn die Dateiliste vollständig ist.
    pub fn fraction(&self) -> Option<f32> {
        (self.discovery_done && self.files_discovered > 0).then(|| (self.files_done as f32 / self.files_discovered as f32).clamp(0.0, 1.0))
    }

    pub fn files_per_second(&self) -> f64 {
        let s = self.elapsed.as_secs_f64();
        if s > 0.2 { self.files_done as f64 / s } else { 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub kind: ScanKind,
    pub status: ScanStatus,
    pub files_scanned: u64,
    pub files_skipped: u64,
    pub bytes_scanned: u64,
    pub threats: u64,
    pub errors: u64,
    pub error_samples: Vec<String>,
    pub duration: Duration,
    pub started_at: i64,
    pub detections: Vec<Detection>,
}

#[derive(Debug, Clone)]
pub enum ScanEvent {
    Started { kind: ScanKind },
    Progress(ScanProgress),
    Detection(Detection),
    Finished(ScanSummary),
}

pub struct ScanHandle {
    pub events: Receiver<ScanEvent>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ScanHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        // Pause aufheben, damit Worker den Abbruch bemerken
        self.pause.store(false, Ordering::SeqCst);
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause.store(paused, Ordering::SeqCst);
    }

    pub fn is_paused(&self) -> bool {
        self.pause.load(Ordering::SeqCst)
    }
}

impl Drop for ScanHandle {
    fn drop(&mut self) {
        self.cancel();
        // Nicht blockieren: der Koordinator beendet sich selbst, sobald die Worker fertig sind.
        let _ = self.thread.take();
    }
}

struct WorkItem {
    path: PathBuf,
    stage: ScanStage,
}

enum WorkerMsg {
    Done { stage: ScanStage, outcome: FileOutcome },
    WalkError(String),
}

pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// Startet einen Scan im Hintergrund. `wake` wird nach jedem Ereignis aufgerufen
/// (die GUI nutzt es für `request_repaint`).
pub fn start(engine: Arc<Engine>, request: ScanRequest, wake: Option<Wake>) -> ScanHandle {
    let (tx, rx) = unbounded();
    let cancel = Arc::new(AtomicBool::new(false));
    let pause = Arc::new(AtomicBool::new(false));
    let (c, p) = (cancel.clone(), pause.clone());
    let thread = std::thread::Builder::new()
        .name("sentinel-scan".into())
        .spawn(move || run(engine, request, tx, c, p, wake))
        .expect("Scan-Thread konnte nicht gestartet werden");
    ScanHandle { events: rx, cancel, pause, thread: Some(thread) }
}

fn pseudo_fs(path: &Path) -> bool {
    cfg!(unix) && matches!(path.to_str(), Some("/proc" | "/sys" | "/dev" | "/run" | "/var/run" | "/snap"))
}

fn run(engine: Arc<Engine>, request: ScanRequest, tx: Sender<ScanEvent>, cancel: Arc<AtomicBool>, pause: Arc<AtomicBool>, wake: Option<Wake>) {
    let started = Instant::now();
    let started_at = now_ts();
    let send = |ev: ScanEvent| {
        let _ = tx.send(ev);
        if let Some(w) = &wake {
            w();
        }
    };
    send(ScanEvent::Started { kind: request.kind });

    let (work_tx, work_rx) = bounded::<WorkItem>(100_000);
    let (res_tx, res_rx) = unbounded::<WorkerMsg>();
    let discovered = Arc::new(AtomicU64::new(0));
    let discovery_done = Arc::new(AtomicBool::new(false));

    // ---- Walker ---------------------------------------------------------------------------
    let walker = {
        let (cancel, discovered, done) = (cancel.clone(), discovered.clone(), discovery_done.clone());
        let res_tx = res_tx.clone();
        let engine = engine.clone();
        let request = request.clone();
        std::thread::Builder::new()
            .name("sentinel-walk".into())
            .spawn(move || {
                let extras: HashSet<PathBuf> = request.extra_files.iter().cloned().collect();
                'outer: {
                    for p in &request.extra_files {
                        if cancel.load(Ordering::Relaxed) {
                            break 'outer;
                        }
                        discovered.fetch_add(1, Ordering::Relaxed);
                        if work_tx.send(WorkItem { path: p.clone(), stage: ScanStage::Startup }).is_err() {
                            break 'outer;
                        }
                    }
                    let settings = engine.settings().clone();
                    for root in &request.roots {
                        let walk = WalkDir::new(root)
                            .follow_links(false)
                            .into_iter()
                            .filter_entry(|e| if e.file_type().is_dir() { !pseudo_fs(e.path()) && !settings.is_excluded(e.path()) } else { true });
                        for entry in walk {
                            if cancel.load(Ordering::Relaxed) {
                                break 'outer;
                            }
                            match entry {
                                Ok(e) if e.file_type().is_file() => {
                                    if extras.contains(e.path()) {
                                        continue;
                                    }
                                    discovered.fetch_add(1, Ordering::Relaxed);
                                    if work_tx.send(WorkItem { path: e.into_path(), stage: ScanStage::Files }).is_err() {
                                        break 'outer;
                                    }
                                }
                                Ok(_) => {}
                                Err(err) => {
                                    let _ = res_tx.send(WorkerMsg::WalkError(err.to_string()));
                                }
                            }
                        }
                    }
                }
                done.store(true, Ordering::SeqCst);
            })
            .expect("Walker-Thread")
    };

    // ---- Worker ---------------------------------------------------------------------------
    let mut workers = Vec::new();
    for i in 0..engine.settings().worker_threads() {
        let (engine, rx, res_tx) = (engine.clone(), work_rx.clone(), res_tx.clone());
        let (cancel, pause) = (cancel.clone(), pause.clone());
        workers.push(
            std::thread::Builder::new()
                .name(format!("sentinel-worker-{i}"))
                .spawn(move || {
                    loop {
                        while pause.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
                            std::thread::sleep(Duration::from_millis(40));
                        }
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        match rx.recv() {
                            Ok(item) => {
                                let outcome = engine.scan_file(&item.path);
                                if res_tx.send(WorkerMsg::Done { stage: item.stage, outcome }).is_err() {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                })
                .expect("Worker-Thread"),
        );
    }
    drop(work_rx);
    drop(res_tx);

    // ---- Koordinator ----------------------------------------------------------------------
    let mut progress = ScanProgress {
        stage: ScanStage::Startup,
        files_done: 0,
        files_scanned: 0,
        files_discovered: 0,
        bytes_scanned: 0,
        threats: 0,
        errors: 0,
        current: None,
        elapsed: Duration::ZERO,
        discovery_done: false,
        paused: false,
    };
    let mut skipped = 0u64;
    let mut error_samples: Vec<String> = Vec::new();
    let mut all: Vec<Detection> = Vec::new();
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    loop {
        match res_rx.recv_timeout(Duration::from_millis(100)) {
            Ok(WorkerMsg::Done { stage, outcome }) => {
                progress.files_done += 1;
                progress.stage = stage;
                match &outcome.status {
                    FileStatus::Scanned | FileStatus::Partial => {
                        progress.files_scanned += 1;
                        progress.bytes_scanned += outcome.size;
                    }
                    FileStatus::Excluded | FileStatus::NotRegular => skipped += 1,
                    FileStatus::Error(msg) => {
                        progress.errors += 1;
                        if error_samples.len() < 50 {
                            error_samples.push(format!("{}: {msg}", outcome.path.display()));
                        }
                    }
                }
                if !outcome.detections.is_empty() {
                    progress.threats += 1;
                    for d in &outcome.detections {
                        send(ScanEvent::Detection(d.clone()));
                    }
                    all.extend(outcome.detections);
                }
                progress.current = Some(outcome.path);
            }
            Ok(WorkerMsg::WalkError(msg)) => {
                progress.errors += 1;
                if error_samples.len() < 50 {
                    error_samples.push(msg);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if last_emit.elapsed() >= Duration::from_millis(100) {
            progress.files_discovered = discovered.load(Ordering::Relaxed);
            progress.discovery_done = discovery_done.load(Ordering::SeqCst);
            progress.elapsed = started.elapsed();
            progress.paused = pause.load(Ordering::Relaxed);
            send(ScanEvent::Progress(progress.clone()));
            last_emit = Instant::now();
        }
    }

    let _ = walker.join();
    for w in workers {
        let _ = w.join();
    }
    let cancelled = cancel.load(Ordering::SeqCst);
    send(ScanEvent::Finished(ScanSummary {
        kind: request.kind,
        status: if cancelled { ScanStatus::Cancelled } else { ScanStatus::Completed },
        files_scanned: progress.files_scanned,
        files_skipped: skipped,
        bytes_scanned: progress.bytes_scanned,
        threats: progress.threats,
        errors: progress.errors,
        error_samples,
        duration: started.elapsed(),
        started_at,
        detections: all,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;
    use crate::signatures::SignatureDb;
    use crate::testfiles;

    fn engine(settings: Settings) -> Arc<Engine> {
        Arc::new(Engine::new(Arc::new(SignatureDb::builtin()), settings))
    }

    fn collect(handle: &ScanHandle) -> (Vec<Detection>, ScanSummary, usize) {
        let mut dets = Vec::new();
        let mut progress_events = 0;
        loop {
            match handle.events.recv_timeout(Duration::from_secs(30)).expect("Scan hängt") {
                ScanEvent::Detection(d) => dets.push(d),
                ScanEvent::Progress(_) => progress_events += 1,
                ScanEvent::Finished(s) => return (dets, s, progress_events),
                ScanEvent::Started { .. } => {}
            }
        }
    }

    #[test]
    fn scans_a_tree_and_reports_threats() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..40 {
            std::fs::write(dir.path().join(format!("clean{i}.txt")), format!("harmlos {i}")).unwrap();
        }
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        testfiles::write_sentinel_test(&dir.path().join("sub/virus.txt")).unwrap();
        testfiles::write_sentinel_test(&dir.path().join("sub/test.txt")).unwrap();

        let h = start(
            engine(Settings::default()),
            ScanRequest { kind: ScanKind::Custom, roots: vec![dir.path().to_path_buf()], extra_files: vec![] },
            None,
        );
        let (dets, summary, _) = collect(&h);
        assert_eq!(summary.status, ScanStatus::Completed);
        assert_eq!(summary.files_scanned, 42);
        assert_eq!(summary.threats, 2);
        assert_eq!(dets.len(), 2);
        assert_eq!(summary.detections.len(), 2);
    }

    #[test]
    fn extra_files_are_scanned_once_and_first() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.txt");
        testfiles::write_sentinel_test(&f).unwrap();
        let h = start(
            engine(Settings::default()),
            ScanRequest { kind: ScanKind::Quick, roots: vec![dir.path().to_path_buf()], extra_files: vec![f.clone()] },
            None,
        );
        let (dets, summary, _) = collect(&h);
        assert_eq!(summary.files_scanned, 1);
        assert_eq!(dets.len(), 1);
    }

    #[test]
    fn cancel_stops_the_scan() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..2000 {
            std::fs::write(dir.path().join(format!("f{i}.bin")), vec![i as u8; 4096]).unwrap();
        }
        let h = start(
            engine(Settings { threads: 1, ..Settings::default() }),
            ScanRequest { kind: ScanKind::Custom, roots: vec![dir.path().to_path_buf()], extra_files: vec![] },
            None,
        );
        h.cancel();
        let (_, summary, _) = collect(&h);
        assert_eq!(summary.status, ScanStatus::Cancelled);
        assert!(summary.files_scanned < 2000);
    }

    #[test]
    fn pause_blocks_progress_until_resumed() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..200 {
            std::fs::write(dir.path().join(format!("f{i}.txt")), format!("x{i}")).unwrap();
        }
        let h = start(
            engine(Settings { threads: 1, ..Settings::default() }),
            ScanRequest { kind: ScanKind::Custom, roots: vec![dir.path().to_path_buf()], extra_files: vec![] },
            None,
        );
        h.set_paused(true);
        std::thread::sleep(Duration::from_millis(400));
        let before: Vec<_> = h.events.try_iter().collect();
        let done_before = before.iter().filter_map(|e| if let ScanEvent::Progress(p) = e { Some(p.files_done) } else { None }).max().unwrap_or(0);
        std::thread::sleep(Duration::from_millis(300));
        let during: Vec<_> = h.events.try_iter().collect();
        let done_during =
            during.iter().filter_map(|e| if let ScanEvent::Progress(p) = e { Some(p.files_done) } else { None }).max().unwrap_or(done_before);
        assert!(done_during <= done_before + 1, "während der Pause darf nichts weiterlaufen ({done_before} -> {done_during})");
        h.set_paused(false);
        let (_, summary, _) = collect(&h);
        assert_eq!(summary.status, ScanStatus::Completed);
        assert_eq!(summary.files_scanned, 200);
    }

    #[test]
    fn unreadable_start_path_is_reported_not_fatal() {
        let h = start(
            engine(Settings::default()),
            ScanRequest { kind: ScanKind::Custom, roots: vec![PathBuf::from("/definitiv/nicht/vorhanden")], extra_files: vec![] },
            None,
        );
        let (_, summary, _) = collect(&h);
        assert_eq!(summary.files_scanned, 0);
        assert!(summary.errors >= 1);
    }
}
