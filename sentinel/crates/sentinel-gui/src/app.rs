//! Anwendungszustand, Ereignisverarbeitung und Fensteraufbau.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use egui::{Align, Align2, Color32, Context, Id, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use sentinel_engine::journal::{self, Journal, JournalEntry, JournalKind, Stats, now_ts};
use sentinel_engine::quarantine::{Quarantine, QuarantineItem};
use sentinel_engine::realtime::{self, RealtimeEvent, RealtimeGuard};
use sentinel_engine::scanner::{self, ScanEvent, ScanHandle, ScanProgress, ScanRequest, ScanStatus, ScanSummary};
use sentinel_engine::types::{Detection, ScanKind, Verdict};
use sentinel_engine::{DataPaths, Engine, Settings, SignatureDb, targets};

use crate::background::{Background, Mood};
use crate::glass::{self, GlassStyle};
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Scan,
    Realtime,
    Quarantine,
    Whitelist,
    Journal,
    Settings,
}

impl Page {
    pub const ALL: [Page; 7] = [Page::Overview, Page::Scan, Page::Realtime, Page::Quarantine, Page::Whitelist, Page::Journal, Page::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Page::Overview => "Übersicht",
            Page::Scan => "Scan",
            Page::Realtime => "Echtzeitschutz",
            Page::Quarantine => "Quarantäne",
            Page::Whitelist => "Whitelist",
            Page::Journal => "Protokoll",
            Page::Settings => "Einstellungen",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Overview => theme::icons::HOUSE_SIMPLE,
            Page::Scan => theme::icons::MAGNIFYING_GLASS,
            Page::Realtime => theme::icons::LIGHTNING,
            Page::Quarantine => theme::icons::ARCHIVE_BOX,
            Page::Whitelist => theme::icons::SHIELD_CHECK,
            Page::Journal => theme::icons::CLOCK_COUNTER_CLOCKWISE,
            Page::Settings => theme::icons::SLIDERS_HORIZONTAL,
        }
    }

    pub fn index(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
}

pub struct RunningScan {
    pub handle: ScanHandle,
    pub kind: ScanKind,
    pub progress: Option<ScanProgress>,
    pub detections: Vec<Detection>,
    pub started: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowState {
    Pending,
    Quarantined,
    Ignored,
    Allowed,
    Deleted,
    Failed,
}

#[derive(Clone, Debug)]
pub struct ResultRow {
    pub detection: Detection,
    pub state: RowState,
    pub note: Option<String>,
}

#[derive(Clone, Debug)]
pub struct FeedItem {
    pub ts: i64,
    pub path: PathBuf,
    pub name: Option<String>,
    pub verdict: Verdict,
    pub quarantined: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub born: f64,
}

pub enum ConfirmAction {
    DeleteResult(usize),
    DeleteQuarantine(String),
    ClearQuarantine,
    ClearJournal,
    AllowResult(usize),
}

pub struct Confirm {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

pub enum DialogKind {
    ScanFolder,
    ScanFile,
    Exclusion,
    /// Einzelne Dateien auf die Whitelist (nach Pfad).
    WhitelistFile,
    /// Dateien nach Inhalt (SHA-256) zulassen.
    WhitelistHash,
    ImportHashes,
    WatchFolder,
}

pub struct SentinelApp {
    pub paths: DataPaths,
    pub settings: Settings,
    pub db: Arc<SignatureDb>,
    pub engine: Arc<Engine>,
    pub quarantine: Arc<Quarantine>,
    pub journal: Arc<Journal>,
    pub stats: Stats,

    pub page: Page,
    pub bg: Background,
    pub t0: Instant,

    // Scan
    pub scan_choice: usize,
    pub custom_paths: Vec<PathBuf>,
    pub path_input: String,
    pub running: Option<RunningScan>,
    pub last_summary: Option<ScanSummary>,
    pub results: Vec<ResultRow>,

    // Echtzeitschutz
    pub realtime: Option<RealtimeGuard>,
    pub realtime_error: Option<String>,
    pub feed: VecDeque<FeedItem>,

    // Quarantäne / Protokoll
    pub q_items: Vec<QuarantineItem>,
    pub q_dirty: bool,
    pub q_selected: Option<String>,
    pub journal_entries: Vec<JournalEntry>,
    pub journal_dirty: bool,

    // Einstellungen
    pub exclusion_input: String,
    pub hash_import_info: Option<String>,
    pub updates: crate::updates::UpdateUi,

    // UI
    pub toasts: Vec<Toast>,
    pub confirm: Option<Confirm>,
    pub dialog_rx: Option<(DialogKind, mpsc::Receiver<Option<Vec<PathBuf>>>)>,
    pub scroll_reset: bool,
    pub count_anim: [f32; 4],
}

pub(crate) fn engine_for(db: &Arc<SignatureDb>, settings: &Settings, paths: &DataPaths) -> Arc<Engine> {
    let mut s = settings.clone();
    // Eigene Daten (Regeldateien, Quarantäne) werden nie gescannt: sie enthalten Muster bzw. isolierte Funde.
    s.exclusions.push(paths.root().display().to_string());
    Arc::new(Engine::new(db.clone(), s))
}

impl SentinelApp {
    pub fn new(cc: &eframe::CreationContext<'_>, paths: DataPaths) -> Self {
        theme::apply(&cc.egui_ctx);
        Self::with_paths(paths)
    }

    pub fn with_paths(paths: DataPaths) -> Self {
        paths.ensure().ok();
        let settings = Settings::load(&paths.config_file());
        let db = Arc::new(SignatureDb::load_for(&paths));
        let engine = engine_for(&db, &settings, &paths);
        let quarantine = Arc::new(Quarantine::open(paths.quarantine_dir()).unwrap_or_else(|e| {
            log::error!("Quarantäne nicht verfügbar: {e}");
            let fallback = std::env::temp_dir().join("sentinel-quarantine");
            Quarantine::open(fallback).expect("Quarantäne-Ordner")
        }));
        let journal = Arc::new(Journal::open(paths.journal_file()));
        let stats = Stats::load(&paths.state_file());
        let updates = crate::updates::UpdateUi::new(&paths, &settings);
        let mut app = SentinelApp {
            paths,
            settings,
            db,
            engine,
            quarantine,
            journal,
            stats,
            page: Page::Overview,
            bg: Background::new(),
            t0: Instant::now(),
            scan_choice: 0,
            custom_paths: Vec::new(),
            path_input: String::new(),
            running: None,
            last_summary: None,
            results: Vec::new(),
            realtime: None,
            realtime_error: None,
            feed: VecDeque::new(),
            q_items: Vec::new(),
            q_dirty: true,
            q_selected: None,
            journal_entries: Vec::new(),
            journal_dirty: true,
            exclusion_input: String::new(),
            hash_import_info: None,
            updates,
            toasts: Vec::new(),
            confirm: None,
            dialog_rx: None,
            scroll_reset: false,
            count_anim: [0.0; 4],
        };
        app.refresh_lists();
        app
    }

    // ------------------------------------------------------------------ Zustand & Hilfen

    pub fn refresh_lists(&mut self) {
        if self.q_dirty {
            self.q_items = self.quarantine.list();
            self.q_dirty = false;
            if let Some(sel) = &self.q_selected
                && !self.q_items.iter().any(|i| &i.id == sel)
            {
                self.q_selected = None;
            }
        }
        if self.journal_dirty {
            self.journal_entries = self.journal.recent(300);
            self.journal_dirty = false;
        }
    }

    pub fn log(&mut self, kind: JournalKind, title: impl Into<String>, detail: impl Into<String>) {
        self.journal.append(kind, title, detail);
        self.journal_dirty = true;
    }

    pub fn toast(&mut self, kind: ToastKind, text: impl Into<String>, now: f64) {
        self.toasts.push(Toast { text: text.into(), kind, born: now });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn save_settings(&mut self) {
        if let Err(e) = self.settings.save(&self.paths.config_file()) {
            log::warn!("Einstellungen konnten nicht gespeichert werden: {e}");
        }
        self.engine = engine_for(&self.db, &self.settings, &self.paths);
        // Echtzeitschutz mit neuen Einstellungen neu starten
        if self.realtime.is_some() {
            self.stop_realtime();
            self.start_realtime(None);
        }
    }

    pub fn reload_signatures(&mut self) {
        let db = SignatureDb::load_for(&self.paths);
        self.adopt_db(db);
    }

    /// Setzt eine fertig geladene Signatur-Datenbank ein (Engine und Echtzeitschutz folgen).
    pub fn adopt_db(&mut self, db: SignatureDb) {
        self.db = Arc::new(db);
        self.engine = engine_for(&self.db, &self.settings, &self.paths);
        if self.realtime.is_some() {
            self.stop_realtime();
            self.start_realtime(None);
        }
    }

    pub fn pending_threats(&self) -> usize {
        self.results.iter().filter(|r| r.state == RowState::Pending).count()
    }

    pub fn protection_layers(&self) -> [(bool, &'static str); 4] {
        [
            (self.realtime.is_some(), "Echtzeitschutz"),
            (self.settings.heuristics, "Heuristik"),
            (self.settings.scan_archives, "Archiv-Scan"),
            (self.settings.detect_pup, "Unerwünschte Programme"),
        ]
    }

    pub fn mood(&self) -> Mood {
        if self.pending_threats() > 0 {
            Mood::Alert
        } else if self.running.is_some() {
            Mood::Busy
        } else {
            Mood::Calm
        }
    }

    pub fn watch_dirs(&self) -> Vec<PathBuf> {
        if self.settings.watch_dirs.is_empty() { targets::default_watch_dirs() } else { self.settings.watch_dirs.clone() }
    }

    // ------------------------------------------------------------------ Scan

    pub fn start_scan(&mut self, ctx: &Context, kind: ScanKind) {
        if self.running.is_some() {
            return;
        }
        let (roots, extra) = match kind {
            ScanKind::Quick => {
                let mut extra = targets::running_process_images();
                extra.extend(targets::autostart_executables());
                (targets::quick_scan_roots(), extra)
            }
            ScanKind::Full => (targets::full_scan_roots(), Vec::new()),
            ScanKind::Custom => (self.custom_paths.clone(), Vec::new()),
        };
        if roots.is_empty() && extra.is_empty() {
            let now = ctx.input(|i| i.time);
            self.toast(ToastKind::Warning, "Bitte zuerst einen Ordner oder eine Datei auswählen.", now);
            return;
        }
        let c = ctx.clone();
        let handle =
            scanner::start(self.engine.clone(), ScanRequest { kind, roots, extra_files: extra }, Some(Arc::new(move || c.request_repaint())));
        self.results.clear();
        self.last_summary = None;
        self.running = Some(RunningScan { handle, kind, progress: None, detections: Vec::new(), started: Instant::now() });
        self.log(JournalKind::Scan, format!("{} gestartet", kind.label()), "");
        self.page = Page::Scan;
    }

    fn on_scan_finished(&mut self, summary: ScanSummary, now: f64) {
        self.stats.record_scan(&summary);
        let _ = self.stats.save(&self.paths.state_file());
        let status = if summary.status == ScanStatus::Completed { "abgeschlossen" } else { "abgebrochen" };
        self.log(
            JournalKind::Scan,
            format!("{} {status}", summary.kind.label()),
            format!("{} Dateien geprüft, {} Funde", util::format_count(summary.files_scanned), summary.threats),
        );
        for d in &summary.detections {
            self.log(JournalKind::Threat, format!("{} gefunden", d.name), d.display_path());
        }
        self.results = summary.detections.iter().cloned().map(|detection| ResultRow { detection, state: RowState::Pending, note: None }).collect();
        if summary.status == ScanStatus::Completed {
            if summary.threats == 0 {
                self.toast(ToastKind::Success, "Scan abgeschlossen – keine Bedrohungen gefunden.", now);
            } else {
                self.toast(ToastKind::Warning, format!("Scan abgeschlossen – {} Bedrohung(en) gefunden.", summary.threats), now);
            }
        } else {
            self.toast(ToastKind::Info, "Scan abgebrochen.", now);
        }
        self.last_summary = Some(summary);
        self.running = None;
    }

    pub fn quarantine_result(&mut self, idx: usize, now: f64) {
        let Some(row) = self.results.get(idx) else { return };
        let det = row.detection.clone();
        match self.quarantine.add(&det.path, &det) {
            Ok(item) => {
                self.log(JournalKind::Quarantine, format!("{} isoliert", det.name), det.path.display().to_string());
                self.results[idx].state = RowState::Quarantined;
                // weitere Funde in derselben Datei (z. B. mehrere Archiv-Einträge) gelten als erledigt
                for r in self.results.iter_mut().filter(|r| r.detection.path == det.path && r.state == RowState::Pending) {
                    r.state = RowState::Quarantined;
                }
                self.q_dirty = true;
                self.toast(ToastKind::Success, format!("„{}“ wurde isoliert.", file_name(&item.original_path)), now);
            }
            Err(e) => {
                self.results[idx].state = RowState::Failed;
                self.results[idx].note = Some(e.to_string());
                self.toast(ToastKind::Error, format!("Isolieren fehlgeschlagen: {e}"), now);
            }
        }
    }

    pub fn quarantine_all_results(&mut self, now: f64) {
        let pending: Vec<usize> = self.results.iter().enumerate().filter(|(_, r)| r.state == RowState::Pending).map(|(i, _)| i).collect();
        for i in pending {
            if self.results[i].state == RowState::Pending {
                self.quarantine_result(i, now);
            }
        }
    }

    fn delete_result(&mut self, idx: usize, now: f64) {
        let Some(row) = self.results.get(idx) else { return };
        let path = row.detection.path.clone();
        match std::fs::remove_file(&path) {
            Ok(()) => {
                self.log(JournalKind::Delete, "Datei gelöscht", path.display().to_string());
                for r in self.results.iter_mut().filter(|r| r.detection.path == path) {
                    r.state = RowState::Deleted;
                }
                self.toast(ToastKind::Success, format!("„{}“ wurde gelöscht.", file_name(&path)), now);
            }
            Err(e) => {
                self.results[idx].state = RowState::Failed;
                self.results[idx].note = Some(e.to_string());
                self.toast(ToastKind::Error, format!("Löschen fehlgeschlagen: {e}"), now);
            }
        }
    }

    fn allow_result(&mut self, idx: usize, now: f64) {
        let Some(row) = self.results.get(idx) else { return };
        let sha = row.detection.sha256.clone();
        if !self.settings.allowed_hashes.contains(&sha) {
            self.settings.allowed_hashes.push(sha.clone());
            self.save_settings();
        }
        for r in self.results.iter_mut().filter(|r| r.detection.sha256 == sha) {
            r.state = RowState::Allowed;
        }
        self.log(JournalKind::Settings, "Datei dauerhaft zugelassen", self.results[idx].detection.display_path());
        self.toast(ToastKind::Info, "Die Datei wird künftig nicht mehr gemeldet.", now);
    }

    // ------------------------------------------------------------------ Echtzeitschutz

    pub fn start_realtime(&mut self, ctx: Option<&Context>) {
        if self.realtime.is_some() {
            return;
        }
        let wake: Option<scanner::Wake> = ctx.map(|c| {
            let c = c.clone();
            Arc::new(move || c.request_repaint()) as scanner::Wake
        });
        match realtime::start(self.engine.clone(), Some(self.quarantine.clone()), self.watch_dirs(), self.settings.auto_quarantine, wake) {
            Ok(guard) => {
                self.realtime = Some(guard);
                self.realtime_error = None;
            }
            Err(e) => {
                // Die Einstellung bleibt unverändert; ein einmaliger Fehler soll sie nicht dauerhaft abschalten.
                self.realtime_error = Some(e.to_string());
            }
        }
    }

    pub fn stop_realtime(&mut self) {
        self.realtime = None;
    }

    fn poll_realtime(&mut self, now: f64) {
        let Some(guard) = &self.realtime else { return };
        let events: Vec<RealtimeEvent> = guard.events.try_iter().collect();
        for ev in events {
            match ev {
                RealtimeEvent::Started { dirs } => {
                    self.log(JournalKind::Realtime, "Echtzeitschutz aktiv", format!("{} Ordner überwacht", dirs.len()));
                }
                RealtimeEvent::Scanned { path } => {
                    self.feed.push_front(FeedItem { ts: now_ts(), path, name: None, verdict: Verdict::Clean, quarantined: false });
                }
                RealtimeEvent::Detected { detection, quarantined, error } => {
                    let q = quarantined.is_some();
                    self.log(
                        JournalKind::Threat,
                        format!("{} {}", detection.name, if q { "blockiert und isoliert" } else { "gefunden" }),
                        detection.display_path(),
                    );
                    self.feed.push_front(FeedItem {
                        ts: now_ts(),
                        path: detection.path.clone(),
                        name: Some(detection.name.clone()),
                        verdict: detection.verdict,
                        quarantined: q,
                    });
                    if q {
                        self.q_dirty = true;
                        self.toast(ToastKind::Warning, format!("{} wurde automatisch isoliert.", detection.name), now);
                    } else {
                        let msg = error.map(|e| format!(" ({e})")).unwrap_or_default();
                        self.toast(ToastKind::Error, format!("Bedrohung entdeckt: {}{msg}", detection.name), now);
                    }
                }
                RealtimeEvent::WatchError(e) => self.realtime_error = Some(e),
            }
        }
        self.feed.truncate(60);
    }

    // ------------------------------------------------------------------ Dialoge

    pub fn open_dialog(&mut self, ctx: &Context, kind: DialogKind) {
        if self.dialog_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let c = ctx.clone();
        let multi_file = matches!(kind, DialogKind::ScanFile | DialogKind::WhitelistFile | DialogKind::WhitelistHash);
        let want_file = matches!(kind, DialogKind::ScanFile | DialogKind::ImportHashes | DialogKind::WhitelistFile | DialogKind::WhitelistHash);
        std::thread::spawn(move || {
            let dialog = rfd::FileDialog::new();
            let result = if want_file {
                if multi_file { dialog.pick_files() } else { dialog.pick_file().map(|f| vec![f]) }
            } else {
                dialog.pick_folder().map(|f| vec![f])
            };
            let _ = tx.send(result);
            c.request_repaint();
        });
        self.dialog_rx = Some((kind, rx));
    }

    fn poll_dialog(&mut self, now: f64) {
        let Some((_, rx)) = &self.dialog_rx else { return };
        let Ok(result) = rx.try_recv() else { return };
        let (kind, _) = self.dialog_rx.take().expect("vorhanden");
        let Some(paths) = result else { return };
        match kind {
            DialogKind::ScanFolder | DialogKind::ScanFile => {
                for p in paths {
                    if !self.custom_paths.contains(&p) {
                        self.custom_paths.push(p);
                    }
                }
            }
            DialogKind::WhitelistHash => {
                let mut added = 0;
                for p in paths {
                    match sentinel_engine::hashing::sha256_file(&p) {
                        Ok(h) => {
                            let hex = sentinel_engine::hashing::to_hex(&h);
                            if !self.settings.allowed_hashes.contains(&hex) {
                                self.settings.allowed_hashes.push(hex);
                                added += 1;
                            }
                        }
                        Err(e) => self.toast(ToastKind::Error, format!("„{}“ nicht lesbar: {e}", file_name(&p)), now),
                    }
                }
                if added > 0 {
                    self.save_settings();
                    self.log(JournalKind::Settings, "Whitelist: Dateien per Inhalt zugelassen", format!("{added} Datei(en)"));
                    self.toast(ToastKind::Success, format!("{added} Datei(en) zugelassen."), now);
                }
            }
            DialogKind::Exclusion | DialogKind::WhitelistFile => {
                for p in paths {
                    let s = p.display().to_string();
                    if !self.settings.exclusions.contains(&s) {
                        self.settings.exclusions.push(s);
                    }
                }
                self.save_settings();
            }
            DialogKind::WatchFolder => {
                let mut dirs = self.settings.watch_dirs.clone();
                if dirs.is_empty() {
                    dirs = targets::default_watch_dirs();
                }
                for p in paths {
                    if !dirs.contains(&p) {
                        dirs.push(p);
                    }
                }
                self.settings.watch_dirs = dirs;
                self.save_settings();
            }
            DialogKind::ImportHashes => {
                if let Some(file) = paths.first() {
                    match self.import_hash_list(file) {
                        Ok(n) => {
                            self.hash_import_info = Some(format!("{} Hashes aus „{}“ importiert.", util::format_count(n as u64), file_name(file)));
                            self.toast(ToastKind::Success, format!("{} Hashes importiert.", util::format_count(n as u64)), now);
                            self.log(JournalKind::Settings, "Hash-Liste importiert", file.display().to_string());
                        }
                        Err(e) => {
                            self.hash_import_info = Some(format!("Import fehlgeschlagen: {e}"));
                            self.toast(ToastKind::Error, format!("Import fehlgeschlagen: {e}"), now);
                        }
                    }
                }
            }
        }
    }

    fn import_hash_list(&mut self, file: &std::path::Path) -> Result<usize, String> {
        let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Import".into());
        let (normalized, n) = sentinel_engine::signatures::normalize_hash_list(&text, &name, sentinel_engine::Category::Trojan);
        if n == 0 {
            return Err("Die Datei enthält keine SHA-256-Hashes.".into());
        }
        let dir = self.paths.signatures_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(format!("{name}.hashes")), normalized).map_err(|e| e.to_string())?;
        self.reload_signatures();
        Ok(n)
    }

    // ------------------------------------------------------------------ Ereignisschleife

    fn poll(&mut self, ctx: &Context, now: f64) {
        // Scan-Ereignisse
        let mut finished = None;
        if let Some(run) = &mut self.running {
            while let Ok(ev) = run.handle.events.try_recv() {
                match ev {
                    ScanEvent::Progress(p) => run.progress = Some(p),
                    ScanEvent::Detection(d) => run.detections.push(d),
                    ScanEvent::Finished(s) => finished = Some(s),
                    ScanEvent::Started { .. } => {}
                }
            }
        }
        if let Some(s) = finished {
            self.on_scan_finished(s, now);
        }
        self.poll_realtime(now);
        self.poll_dialog(now);
        self.poll_updates(ctx, now);

        // Dateien per Drag & Drop
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            for p in dropped {
                if !self.custom_paths.contains(&p) {
                    self.custom_paths.push(p);
                }
            }
            self.scan_choice = 2;
            self.page = Page::Scan;
        }

        // Echtzeitschutz folgt der Einstellung
        if self.settings.realtime_enabled && self.realtime.is_none() && self.realtime_error.is_none() {
            self.start_realtime(Some(ctx));
        }
        self.refresh_lists();
        self.toasts.retain(|t| now - t.born < 5.0);
    }

    fn run_confirmed(&mut self, action: ConfirmAction, now: f64) {
        match action {
            ConfirmAction::DeleteResult(i) => self.delete_result(i, now),
            ConfirmAction::AllowResult(i) => self.allow_result(i, now),
            ConfirmAction::DeleteQuarantine(id) => match self.quarantine.delete(&id) {
                Ok(()) => {
                    self.log(JournalKind::Delete, "Quarantäne-Eintrag gelöscht", id);
                    self.q_dirty = true;
                    self.toast(ToastKind::Success, "Endgültig gelöscht.", now);
                }
                Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
            },
            ConfirmAction::ClearQuarantine => match self.quarantine.clear() {
                Ok(n) => {
                    self.log(JournalKind::Delete, "Quarantäne geleert", format!("{n} Einträge"));
                    self.q_dirty = true;
                    self.toast(ToastKind::Success, format!("{n} Einträge endgültig gelöscht."), now);
                }
                Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
            },
            ConfirmAction::ClearJournal => {
                self.journal.clear();
                self.journal_dirty = true;
            }
        }
    }

    pub fn restore_from_quarantine(&mut self, id: &str, now: f64) {
        match self.quarantine.restore(id, None) {
            Ok(path) => {
                self.log(JournalKind::Restore, "Datei wiederhergestellt", path.display().to_string());
                self.q_dirty = true;
                self.toast(ToastKind::Success, format!("„{}“ wurde wiederhergestellt.", file_name(&path)), now);
            }
            Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
        }
    }

    // ------------------------------------------------------------------ Aufbau

    /// Zeichnet das gesamte Fenster.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        self.poll(&ctx, now);

        let full = ui.max_rect();
        let animate = !self.settings.reduce_motion;
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let busy = self.running.is_some();
        let mood_moving = self.bg.set_mood(self.mood(), dt);
        let interval = if busy { 1.0 / 30.0 } else { 1.0 / 15.0 };
        let aspect = full.width() / full.height().max(1.0);
        self.bg.update(&ctx, now, aspect, animate, if mood_moving { 1.0 / 30.0 } else { interval });
        self.bg.paint(ui.painter(), full);

        let margin = 18.0;
        let sidebar_w = 244.0;
        let sidebar = Rect::from_min_size(full.min + vec2(margin, margin), vec2(sidebar_w, full.height() - 2.0 * margin));
        let content = Rect::from_min_max(pos2(sidebar.max.x + margin, full.min.y + margin), full.max - vec2(margin, margin));

        self.sidebar(ui, sidebar);
        self.content(ui, content);
        self.overlay(ui, full, now);

        // Wiederholung planen (der Zeitplan für Updates braucht auch bei ruhender Oberfläche einen Takt)
        ctx.request_repaint_after(Duration::from_secs(30));
        if busy || mood_moving {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if animate && focused {
            ctx.request_repaint_after(Duration::from_millis(66));
        } else if !self.toasts.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        ui.painter().extend(glass::glass_shapes(rect, &GlassStyle::sidebar()));

        // Logo
        let logo = Rect::from_min_size(rect.min + vec2(24.0, 26.0), vec2(46.0, 46.0));
        ui.painter().extend(glass::glass_shapes(
            logo,
            &GlassStyle {
                radius: 15.0,
                fill: 0.10,
                sheen: 0.16,
                tint: Some(Color32::from_rgba_unmultiplied(70, 110, 255, 215)),
                rim: 1.4,
                shadow: 0.7,
                glow: 1.2,
            },
        ));
        ui.painter().text(logo.center(), Align2::CENTER_CENTER, theme::icons_fill::SHIELD_CHECK, theme::icon_fill(27.0), Color32::WHITE);
        ui.painter().text(pos2(logo.max.x + 14.0, logo.center().y - 9.0), Align2::LEFT_CENTER, "Sentinel", theme::display(21.0), theme::TEXT);
        ui.painter().text(
            pos2(logo.max.x + 14.0, logo.center().y + 12.0),
            Align2::LEFT_CENTER,
            "Antivirus-Prototyp",
            theme::regular(12.0),
            theme::TEXT_TERTIARY,
        );

        // Navigation
        let item_h = 48.0;
        let gap = 4.0;
        let start_y = rect.min.y + 102.0;
        let idx = self.page.index();
        let target_y = start_y + idx as f32 * (item_h + gap);
        let pill_y = ctx.animate_value_with_time(Id::unique("nav_pill"), target_y, 0.26);
        let pill = Rect::from_min_size(pos2(rect.min.x + 12.0, pill_y), vec2(rect.width() - 24.0, item_h));
        ui.painter().extend(glass::glass_shapes(pill, &GlassStyle::control().brighter(0.05).with_radius(24.0)));

        for (i, page) in Page::ALL.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.min.x + 12.0, start_y + i as f32 * (item_h + gap)), vec2(rect.width() - 24.0, item_h));
            let resp = ui.interact(r, Id::unique(("nav", i)), Sense::click());
            if resp.clicked() && self.page != *page {
                self.page = *page;
                self.scroll_reset = true;
            }
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let active = ctx.animate_bool_with_time(Id::unique(("nav_active", i)), self.page == *page, 0.2);
            let hover = ctx.animate_bool_with_time(Id::unique(("nav_hover", i)), resp.hovered(), 0.12);
            let color = Color32::from_white_alpha((165.0 + 80.0 * active.max(hover * 0.6)) as u8);
            let icon_color = Rgba_mix(theme::TEXT_SECONDARY, theme::white(250), active.max(hover * 0.6));
            ui.painter().text(pos2(r.min.x + 28.0, r.center().y), Align2::CENTER_CENTER, page.icon(), theme::icon_font(21.0), icon_color);
            ui.painter().text(
                pos2(r.min.x + 54.0, r.center().y),
                Align2::LEFT_CENTER,
                page.label(),
                if self.page == *page { theme::semibold(15.0) } else { theme::regular(15.0) },
                color,
            );
            // Badge für offene Funde / Quarantäne
            let badge = match page {
                Page::Scan => self.pending_threats(),
                Page::Quarantine => self.q_items.len(),
                _ => 0,
            };
            if badge > 0 {
                let c = pos2(r.max.x - 26.0, r.center().y);
                let col = if *page == Page::Scan { theme::RED } else { theme::ORANGE };
                ui.painter().circle_filled(c, 11.0, col);
                ui.painter().text(c, Align2::CENTER_CENTER, badge.min(99).to_string(), theme::semibold(12.0), Color32::WHITE);
            }
        }

        // Statusbereich unten
        let info = Rect::from_min_max(pos2(rect.min.x + 14.0, rect.max.y - 118.0), pos2(rect.max.x - 14.0, rect.max.y - 14.0));
        ui.painter().extend(glass::glass_shapes(info, &GlassStyle { radius: 22.0, shadow: 0.0, ..GlassStyle::flat() }));
        let dot = if self.realtime.is_some() { theme::GREEN } else { theme::ORANGE };
        ui.painter().circle_filled(pos2(info.min.x + 20.0, info.min.y + 24.0), 5.0, dot);
        ui.painter().circle_filled(pos2(info.min.x + 20.0, info.min.y + 24.0), 9.0, Color32::from_rgba_unmultiplied(dot.r(), dot.g(), dot.b(), 50));
        ui.painter().text(
            pos2(info.min.x + 36.0, info.min.y + 24.0),
            Align2::LEFT_CENTER,
            if self.realtime.is_some() { "Echtzeitschutz aktiv" } else { "Echtzeitschutz aus" },
            theme::semibold(13.0),
            theme::TEXT,
        );
        let sig = self.db.info();
        let version = match &sig.feed {
            Some(f) => format!("Signaturen {}", sentinel_engine::update::manifest::format_version(f.version)),
            None => format!("Signaturen {}", sig.version),
        };
        ui.painter().text(pos2(info.min.x + 20.0, info.min.y + 52.0), Align2::LEFT_CENTER, version, theme::regular(12.5), theme::TEXT_SECONDARY);
        ui.painter().text(
            pos2(info.min.x + 20.0, info.min.y + 72.0),
            Align2::LEFT_CENTER,
            format!("{} Regeln · {} Hashes", util::format_count(sig.rule_count as u64), util::format_count(sig.hash_count as u64)),
            theme::regular(12.5),
            theme::TEXT_TERTIARY,
        );
        ui.painter().text(
            pos2(info.min.x + 20.0, info.min.y + 91.0),
            Align2::LEFT_CENTER,
            format!("Version {}", sentinel_engine::VERSION),
            theme::regular(11.5),
            theme::TEXT_TERTIARY,
        );
    }

    fn content(&mut self, ui: &mut Ui, rect: Rect) {
        // Der Scrollbereich darf etwas über den Inhalt hinausragen, damit Schatten nicht abgeschnitten werden.
        let clip = rect.expand2(vec2(14.0, 14.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)));
        child.set_clip_rect(clip.intersect(ui.max_rect()));
        let mut area = egui::ScrollArea::vertical().id_salt(("page", self.page.index())).auto_shrink([false, false]);
        if self.scroll_reset {
            area = area.vertical_scroll_offset(0.0);
            self.scroll_reset = false;
        }
        area.show(&mut child, |ui| {
            ui.set_width(rect.width());
            ui.add_space(6.0);
            match self.page {
                Page::Overview => self.page_overview(ui),
                Page::Scan => self.page_scan(ui),
                Page::Realtime => self.page_realtime(ui),
                Page::Quarantine => self.page_quarantine(ui),
                Page::Whitelist => self.page_whitelist(ui),
                Page::Journal => self.page_journal(ui),
                Page::Settings => self.page_settings(ui),
            }
            ui.add_space(28.0);
        });
    }

    fn overlay(&mut self, ui: &mut Ui, full: Rect, now: f64) {
        let ctx = ui.ctx().clone();

        // Ablegen von Dateien
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let r = full.shrink(10.0);
            ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(110));
            ui.painter().extend(glass::glass_shapes(r, &GlassStyle { radius: 34.0, fill: 0.06, shadow: 0.0, ..GlassStyle::card() }));
            ui.painter().text(
                r.center() - vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                theme::icons::DOWNLOAD_SIMPLE,
                theme::icon_font(54.0),
                Color32::WHITE,
            );
            ui.painter().text(r.center() + vec2(0.0, 40.0), Align2::CENTER_CENTER, "Zum Scannen hier ablegen", theme::semibold(20.0), Color32::WHITE);
        }

        // Toasts (oben rechts)
        let mut y = full.min.y + 22.0;
        for t in &self.toasts {
            let age = (now - t.born) as f32;
            let appear = (age / 0.25).clamp(0.0, 1.0);
            let vanish = ((5.0 - age) / 0.3).clamp(0.0, 1.0);
            let a = appear.min(vanish);
            let eased = 1.0 - (1.0 - appear).powi(3);
            let (icon, color) = match t.kind {
                ToastKind::Info => (theme::icons::INFO, theme::CYAN),
                ToastKind::Success => (theme::icons::CHECK_CIRCLE, theme::GREEN),
                ToastKind::Warning => (theme::icons::WARNING, theme::ORANGE),
                ToastKind::Error => (theme::icons::WARNING_OCTAGON, theme::RED),
            };
            let galley = ui.painter().layout(t.text.clone(), theme::regular(14.0), Color32::PLACEHOLDER, 380.0);
            let size = vec2(galley.size().x + 74.0, galley.size().y.max(22.0) + 28.0);
            let x = full.max.x - 24.0 - size.x + (1.0 - eased) * 40.0;
            let r = Rect::from_min_size(pos2(x, y), size);
            let mut layer = ui.painter().clone();
            layer.set_opacity(a);
            layer.extend(glass::glass_shapes(
                r,
                &GlassStyle { radius: 22.0_f32.min(size.y / 2.0), fill: 0.16, sheen: 0.12, shadow: 1.0, ..GlassStyle::card() },
            ));
            layer.text(pos2(r.min.x + 28.0, r.center().y), Align2::CENTER_CENTER, icon, theme::icon_font(22.0), color);
            layer.galley(pos2(r.min.x + 50.0, r.center().y - galley.size().y / 2.0), galley, theme::TEXT);
            y += size.y + 10.0;
        }

        // Bestätigungsdialog
        if self.confirm.is_some() {
            self.confirm_dialog(ui, full, now);
        }
    }

    fn confirm_dialog(&mut self, ui: &mut Ui, full: Rect, now: f64) {
        let ctx = ui.ctx().clone();
        let size = vec2(440.0, 230.0);
        let rect = Rect::from_center_size(full.center(), size);
        let (title, message, label, danger) = {
            let c = self.confirm.as_ref().expect("vorhanden");
            (c.title.clone(), c.message.clone(), c.confirm_label.clone(), c.danger)
        };
        let mut decision: Option<bool> = None;
        // Ein bildschirmgroßer Bereich fängt alle Eingaben ab, solange der Dialog offen ist.
        egui::Area::new(Id::unique("confirm_dialog")).order(egui::Order::Foreground).fixed_pos(full.min).show(&ctx, |ui| {
            let (_, blocker) = ui.allocate_exact_size(full.size(), Sense::click_and_drag());
            ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(130));
            ui.painter().extend(glass::glass_shapes(rect, &GlassStyle { radius: 32.0, fill: 0.20, sheen: 0.14, shadow: 1.4, ..GlassStyle::card() }));
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect.shrink(28.0)).layout(Layout::top_down(Align::Min)));
            child.label(egui::RichText::new(&title).font(theme::display(22.0)).color(theme::TEXT));
            child.add_space(6.0);
            child.add(egui::Label::new(egui::RichText::new(&message).font(theme::regular(14.5)).color(theme::TEXT_SECONDARY)).wrap());
            child.add_space(20.0);
            child.horizontal(|ui| {
                if widgets::button(ui, &label, None, if danger { Kind::Danger } else { Kind::Primary }).clicked() {
                    decision = Some(true);
                }
                if widgets::button(ui, "Abbrechen", None, Kind::Secondary).clicked() {
                    decision = Some(false);
                }
            });
            // Klick auf den abgedunkelten Bereich außerhalb schließt den Dialog nicht (versehentliches Abbrechen vermeiden).
            let _ = blocker;
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            decision = Some(false);
        }
        match decision {
            Some(true) => {
                if let Some(c) = self.confirm.take() {
                    self.run_confirmed(c.action, now);
                }
            }
            Some(false) => self.confirm = None,
            None => {}
        }
    }
}

#[allow(non_snake_case)]
fn Rgba_mix(a: Color32, b: Color32, t: f32) -> Color32 {
    glass::Rgba::from_color(a).mix(glass::Rgba::from_color(b), t.clamp(0.0, 1.0)).to_color()
}

pub fn file_name(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

impl eframe::App for SentinelApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[allow(dead_code)]
fn _assert_send() {
    fn is_send<T: Send>() {}
    is_send::<journal::Journal>();
}
