//! Hintergrund-Updates: Zeitplan, Arbeitsthread und Zustand für die Oberfläche.
//!
//! Der Arbeitsthread ruft dieselbe Engine-Funktion wie die CLI auf (`refresh_all`) und baut bei
//! Neuerungen die Signatur-Datenbank im Thread neu; die Oberfläche tauscht sie nur noch aus.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

use egui::Context;
use sentinel_engine::journal::{JournalKind, now_ts};
use sentinel_engine::update::feeds::{self, FeedConfig, FeedMeta};
use sentinel_engine::update::refresh::{RefreshOptions, RefreshReport, next_due, refresh_all};
use sentinel_engine::update::{UpdateEvent, UpdateStatus, crypto, updater};
use sentinel_engine::{DataPaths, Settings, SignatureDb};

use crate::app::{SentinelApp, ToastKind};

/// So lange ohne erfolgreiche Prüfung gilt der Schutz als veraltet.
pub const STALE_AFTER_SECS: i64 = 7 * 86_400;
/// Die erste automatische Prüfung nach dem Start kommt frühestens nach so vielen Sekunden.
const STARTUP_DELAY: f64 = 20.0;
/// So oft wird geprüft, ob ein Update fällig ist.
const POLL_EVERY: f64 = 30.0;

pub enum JobMsg {
    Event(UpdateEvent),
    Done { report: Box<RefreshReport>, db: Option<Box<SignatureDb>> },
}

#[derive(Default, Clone)]
pub struct JobProgress {
    pub phase: String,
    pub file: String,
    pub done: u64,
    pub total: u64,
}

impl JobProgress {
    fn apply(&mut self, e: UpdateEvent) {
        match e {
            UpdateEvent::Connecting => self.phase = "Verbinde mit der Update-Quelle …".into(),
            UpdateEvent::Verifying => self.phase = "Prüfe Signatur …".into(),
            UpdateEvent::Downloading { file, done, total } => {
                self.phase = "Lade Signaturen …".into();
                self.file = file;
                self.done = done;
                self.total = total;
            }
            UpdateEvent::Installing => {
                self.phase = "Prüfe und installiere …".into();
                self.file.clear();
            }
            UpdateEvent::Feed { name } => {
                self.phase = format!("Aktualisiere Feed „{name}“ …");
                self.file.clear();
                self.total = 0;
            }
        }
    }

    pub fn fraction(&self) -> Option<f32> {
        (self.total > 0 && !self.file.is_empty()).then(|| (self.done as f32 / self.total as f32).clamp(0.0, 1.0))
    }
}

pub struct UpdateJob {
    rx: mpsc::Receiver<JobMsg>,
    pub cancel: Arc<AtomicBool>,
    pub progress: JobProgress,
    pub manual: bool,
}

/// Gesamtzustand des Schutzes durch Updates (für Chips und Hinweise).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Health {
    /// Weder ein Schlüssel noch ein Feed eingerichtet: nur die eingebauten Regeln.
    NotConfigured,
    Busy,
    Failed(String),
    Stale {
        since: i64,
    },
    Current {
        at: i64,
    },
    Never,
}

pub struct UpdateUi {
    pub job: Option<UpdateJob>,
    pub status: UpdateStatus,
    pub feed_meta: BTreeMap<String, FeedMeta>,
    /// Ergebnis des letzten Laufs: `(Fehler?, Text)`.
    pub last_lines: Vec<(bool, String)>,
    pub next_poll: f64,
    pub url_input: String,
    pub url_error: Option<String>,
    pub key_input: String,
    pub key_label: String,
    pub key_error: Option<String>,
    pub feed_name: String,
    pub feed_url: String,
    pub feed_error: Option<String>,
    /// Feed, dessen API-Schlüssel gerade bearbeitet wird.
    pub feed_key_for: Option<String>,
    pub feed_key_input: String,
}

impl UpdateUi {
    pub fn new(paths: &DataPaths, settings: &Settings) -> Self {
        UpdateUi {
            job: None,
            status: updater::status(paths),
            feed_meta: feeds::load_meta(paths),
            last_lines: Vec::new(),
            next_poll: STARTUP_DELAY,
            url_input: settings.update_url.clone(),
            url_error: None,
            key_input: String::new(),
            key_label: String::new(),
            key_error: None,
            feed_name: String::new(),
            feed_url: String::new(),
            feed_error: None,
            feed_key_for: None,
            feed_key_input: String::new(),
        }
    }
}

impl SentinelApp {
    /// Liest Stand und Feed-Zustände neu von der Platte.
    pub fn refresh_update_info(&mut self) {
        self.updates.status = updater::status(&self.paths);
        self.updates.feed_meta = feeds::load_meta(&self.paths);
    }

    /// Gibt es überhaupt etwas zu aktualisieren (Schlüssel oder aktiver Feed)?
    pub fn can_update(&self) -> bool {
        self.updates.status.enabled() || self.settings.feeds.iter().any(|f| f.enabled)
    }

    pub fn update_health(&self, now: i64) -> Health {
        if self.updates.job.is_some() {
            return Health::Busy;
        }
        let st = &self.updates.status;
        if st.enabled() {
            if let Some(e) = &st.state.last_error {
                return Health::Failed(e.clone());
            }
            return match st.state.last_success {
                Some(t) if now - t > STALE_AFTER_SECS => Health::Stale { since: t },
                Some(t) => Health::Current { at: t },
                None => Health::Never,
            };
        }
        let enabled: Vec<&FeedConfig> = self.settings.feeds.iter().filter(|f| f.enabled).collect();
        if enabled.is_empty() {
            return Health::NotConfigured;
        }
        let meta = |f: &FeedConfig| self.updates.feed_meta.get(&f.id);
        if let Some(e) = enabled.iter().find_map(|f| meta(f).and_then(|m| m.error.clone())) {
            return Health::Failed(e);
        }
        let oldest = enabled.iter().map(|f| meta(f).and_then(|m| m.last_check)).collect::<Option<Vec<i64>>>().and_then(|v| v.into_iter().min());
        match oldest {
            Some(t) if now - t > STALE_AFTER_SECS => Health::Stale { since: t },
            Some(t) => Health::Current { at: t },
            None => Health::Never,
        }
    }

    /// Startet im Hintergrund die Aktualisierung von signiertem Paket und Feeds.
    pub fn start_refresh(&mut self, ctx: &Context, manual: bool, force: bool) {
        if self.updates.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (paths, settings) = (self.paths.clone(), self.settings.clone());
        let (ctx2, cancel2) = (ctx.clone(), cancel.clone());
        let spawned = std::thread::Builder::new().name("sentinel-update".into()).spawn(move || {
            let tx_event = tx.clone();
            let ctx_event = ctx2.clone();
            let mut on_event = move |e: UpdateEvent| {
                let _ = tx_event.send(JobMsg::Event(e));
                ctx_event.request_repaint();
            };
            let report = refresh_all(&paths, &settings, RefreshOptions { force, ..RefreshOptions::default() }, &cancel2, &mut on_event);
            // Die neue Datenbank wird hier gebaut, damit die Oberfläche nicht stockt.
            let db = report.changed().then(|| Box::new(SignatureDb::load_for(&paths)));
            let _ = tx.send(JobMsg::Done { report: Box::new(report), db });
            ctx2.request_repaint();
        });
        match spawned {
            Ok(_) => {
                self.updates.job =
                    Some(UpdateJob { rx, cancel, progress: JobProgress { phase: "Starte …".into(), ..JobProgress::default() }, manual });
            }
            Err(e) => {
                let now = ctx.input(|i| i.time);
                self.toast(ToastKind::Error, format!("Update konnte nicht gestartet werden: {e}"), now);
            }
        }
    }

    pub fn cancel_refresh(&mut self) {
        if let Some(job) = &self.updates.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Verarbeitet Meldungen des Arbeitsthreads und startet fällige automatische Updates.
    pub fn poll_updates(&mut self, ctx: &Context, now: f64) {
        let mut done = None;
        let mut died = false;
        if let Some(job) = &mut self.updates.job {
            loop {
                match job.rx.try_recv() {
                    Ok(JobMsg::Event(e)) => job.progress.apply(e),
                    Ok(JobMsg::Done { report, db }) => {
                        done = Some((report, db));
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        died = true;
                        break;
                    }
                }
            }
        }
        if let Some((report, db)) = done {
            let manual = self.updates.job.take().map(|j| j.manual).unwrap_or(false);
            self.finish_refresh(*report, db.map(|b| *b), manual, now);
        } else if died {
            self.updates.job = None;
            self.toast(ToastKind::Error, "Das Update wurde unerwartet beendet.", now);
        }

        // Automatische Updates
        if self.updates.job.is_none() && self.settings.auto_update && now >= self.updates.next_poll {
            self.updates.next_poll = now + POLL_EVERY;
            if next_due(&self.paths, &self.settings).is_some_and(|due| due <= now_ts()) {
                self.start_refresh(ctx, false, false);
            }
        }
    }

    fn finish_refresh(&mut self, report: RefreshReport, db: Option<SignatureDb>, manual: bool, now: f64) {
        report.log_to(&self.journal);
        self.journal_dirty = true;
        self.updates.last_lines = report.lines();
        if let Some(db) = db {
            self.adopt_db(db);
        }
        self.refresh_update_info();

        if report.cancelled() {
            self.toast(ToastKind::Info, "Update abgebrochen.", now);
        } else if report.changed() {
            self.toast(ToastKind::Success, "Signaturen wurden aktualisiert.", now);
        } else if manual {
            match self.updates.last_lines.iter().find(|(err, _)| *err) {
                Some((_, text)) => {
                    let text = text.clone();
                    self.toast(ToastKind::Error, text, now)
                }
                None => self.toast(ToastKind::Success, "Alles ist auf dem neuesten Stand.", now),
            }
        }
    }

    /// Setzt das vorherige Paket wieder ein.
    pub fn rollback_update(&mut self, now: f64) {
        match updater::rollback(&self.paths) {
            Ok(version) => {
                let shown = sentinel_engine::update::manifest::format_version(version);
                self.log(JournalKind::Update, "Signatur-Update zurückgesetzt", format!("Version {shown} wird übersprungen"));
                self.reload_signatures();
                self.refresh_update_info();
                self.toast(ToastKind::Success, "Vorherige Signaturen wiederhergestellt.", now);
            }
            Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
        }
    }

    /// Speichert Einstellungen, die nur Updates betreffen (ohne Engine und Echtzeitschutz neu zu starten).
    pub fn save_update_settings(&mut self) {
        if let Err(e) = self.settings.save(&self.paths.config_file()) {
            log::warn!("Einstellungen konnten nicht gespeichert werden: {e}");
        }
    }

    pub fn apply_update_url(&mut self, now: f64) {
        let text = self.updates.url_input.trim().to_string();
        let url = if text.is_empty() { sentinel_engine::config::DEFAULT_UPDATE_URL.to_string() } else { text };
        match sentinel_engine::update::source::open_source(&url) {
            Ok(_) => {
                self.settings.update_url = url.clone();
                self.updates.url_input = url;
                self.updates.url_error = None;
                self.save_update_settings();
                self.toast(ToastKind::Success, "Update-Quelle gespeichert.", now);
            }
            Err(e) => self.updates.url_error = Some(e.to_string()),
        }
    }

    pub fn add_update_key(&mut self, now: f64) {
        let (key, label) = (self.updates.key_input.clone(), self.updates.key_label.clone());
        match crypto::add_user_key(&self.paths, &key, &label) {
            Ok(added) => {
                self.updates.key_input.clear();
                self.updates.key_label.clear();
                self.updates.key_error = None;
                self.log(JournalKind::Settings, "Update-Schlüssel hinzugefügt", format!("{} ({})", added.label, crypto::pretty_key_id(&added.id)));
                self.refresh_update_info();
                self.toast(ToastKind::Success, format!("Schlüssel „{}“ hinzugefügt.", added.label), now);
            }
            Err(e) => self.updates.key_error = Some(e.to_string()),
        }
    }

    pub fn remove_update_key(&mut self, id: &str, now: f64) {
        match crypto::remove_user_key(&self.paths, id) {
            Ok(true) => {
                self.log(JournalKind::Settings, "Update-Schlüssel entfernt", crypto::pretty_key_id(id));
                // Pakete dieses Herausgebers werden nicht mehr vertraut → Datenbank neu aufbauen.
                self.reload_signatures();
                self.refresh_update_info();
                self.toast(ToastKind::Info, "Schlüssel entfernt.", now);
            }
            Ok(false) => {}
            Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
        }
    }

    pub fn add_feed(&mut self, ctx: &Context, mut feed: FeedConfig, now: f64) -> bool {
        if let Err(e) = feed.validate() {
            self.updates.feed_error = Some(e.to_string());
            return false;
        }
        if self.settings.feeds.iter().any(|f| f.id == feed.id) {
            // gleiche Kennung: durchnummerieren, damit Namensgleichheit kein Hindernis ist
            let base = feed.id.clone();
            let mut n = 2;
            while self.settings.feeds.iter().any(|f| f.id == format!("{base}-{n}")) {
                n += 1;
            }
            feed.id = format!("{base}-{n}");
        }
        self.log(JournalKind::Settings, "Feed hinzugefügt", format!("{} – {}", feed.name, feed.url));
        let name = feed.name.clone();
        self.settings.feeds.push(feed);
        self.save_update_settings();
        self.updates.feed_error = None;
        self.toast(ToastKind::Success, format!("Feed „{name}“ hinzugefügt."), now);
        // gleich laden, damit der Anwender sofort ein Ergebnis sieht
        self.start_refresh(ctx, true, false);
        true
    }

    pub fn remove_feed(&mut self, index: usize, now: f64) {
        if index >= self.settings.feeds.len() {
            return;
        }
        let feed = self.settings.feeds.remove(index);
        feeds::remove_data(&self.paths, &feed.id);
        self.save_update_settings();
        self.log(JournalKind::Settings, "Feed entfernt", feed.name.clone());
        self.reload_signatures();
        self.refresh_update_info();
        self.toast(ToastKind::Info, format!("Feed „{}“ entfernt.", feed.name), now);
    }

    pub fn save_feed_key(&mut self, id: &str, now: f64) {
        let value = self.updates.feed_key_input.clone();
        match feeds::set_secret(&self.paths, id, &value) {
            Ok(()) => {
                self.updates.feed_key_input.clear();
                self.updates.feed_key_for = None;
                self.toast(ToastKind::Success, "API-Schlüssel gespeichert.", now);
            }
            Err(e) => self.toast(ToastKind::Error, e.to_string(), now),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use sentinel_engine::hashing;
    use sentinel_engine::update::pack::{PackOptions, build_pack};

    use super::*;

    fn app() -> (tempfile::TempDir, SentinelApp) {
        let dir = tempfile::tempdir().unwrap();
        let app = SentinelApp::with_paths(DataPaths::at(dir.path().join("data")));
        (dir, app)
    }

    /// Wartet, bis der Arbeitsthread fertig ist und die Oberfläche das Ergebnis übernommen hat.
    fn wait_for_job(app: &mut SentinelApp, ctx: &Context) {
        let started = Instant::now();
        while app.updates.job.is_some() {
            assert!(started.elapsed() < Duration::from_secs(30), "Update hängt");
            std::thread::sleep(Duration::from_millis(10));
            app.poll_updates(ctx, 1.0);
        }
    }

    #[test]
    fn progress_follows_events() {
        let mut p = JobProgress::default();
        assert_eq!(p.fraction(), None);
        p.apply(UpdateEvent::Connecting);
        assert!(p.phase.contains("Verbinde"));
        p.apply(UpdateEvent::Downloading { file: "a.hashes".into(), done: 25, total: 100 });
        assert_eq!(p.fraction(), Some(0.25));
        p.apply(UpdateEvent::Feed { name: "X".into() });
        assert_eq!(p.fraction(), None, "Feeds haben keinen Gesamtfortschritt");
        assert!(p.phase.contains("„X“"));
    }

    #[test]
    fn health_reflects_configuration_and_results() {
        let (_dir, mut app) = app();
        assert_eq!(app.update_health(1_000), Health::NotConfigured);
        assert!(!app.can_update(), "ohne Schlüssel und Feed gibt es nichts zu aktualisieren");

        // Schlüssel eingerichtet, noch nie geprüft
        let key = crypto::generate_signing_key().unwrap();
        app.updates.key_input = crypto::encode_public(&key.verifying_key());
        app.updates.key_label = "Test".into();
        app.add_update_key(0.0);
        assert!(app.updates.key_error.is_none(), "{:?}", app.updates.key_error);
        assert!(app.can_update());
        assert_eq!(app.update_health(1_000), Health::Never);

        app.updates.status.state.last_success = Some(1_000);
        assert_eq!(app.update_health(1_000 + 3600), Health::Current { at: 1_000 });
        assert_eq!(app.update_health(1_000 + STALE_AFTER_SECS + 1), Health::Stale { since: 1_000 });
        app.updates.status.state.last_error = Some("offline".into());
        assert_eq!(app.update_health(2_000), Health::Failed("offline".into()));

        // ungültige Schlüssel werden mit Meldung abgelehnt
        app.updates.key_input = "kein schlüssel".into();
        app.add_update_key(0.0);
        assert!(app.updates.key_error.is_some());
    }

    #[test]
    fn background_update_installs_and_swaps_the_database() {
        let (dir, mut app) = app();
        let ctx = Context::default();
        let key = crypto::generate_signing_key().unwrap();
        app.updates.key_input = crypto::encode_public(&key.verifying_key());
        app.add_update_key(0.0);

        // Paket mit einem Hash bauen und als Quelle eintragen
        let (input, out) = (dir.path().join("in"), dir.path().join("out"));
        std::fs::create_dir_all(&input).unwrap();
        let sample = b"hintergrund-update-probe";
        std::fs::write(input.join("hashes-1.hashes"), format!("# name: Demo.Hintergrund\n{}\n", hashing::to_hex(&hashing::sha256(sample)))).unwrap();
        build_pack(&input, &out, &key, &PackOptions::default()).unwrap();
        app.settings.update_url = out.display().to_string();

        assert!(app.db.lookup_hash(&hashing::sha256(sample)).is_none());
        app.start_refresh(&ctx, true, false);
        assert!(app.updates.job.is_some());
        app.start_refresh(&ctx, true, false); // zweiter Start wird ignoriert
        wait_for_job(&mut app, &ctx);

        assert!(app.db.lookup_hash(&hashing::sha256(sample)).is_some(), "neue Datenbank muss aktiv sein");
        assert!(matches!(app.update_health(sentinel_engine::journal::now_ts()), Health::Current { .. }));
        assert!(app.updates.status.installed.is_some());
        assert!(app.updates.last_lines.iter().any(|(err, text)| !err && text.contains("installiert")), "{:?}", app.updates.last_lines);
        assert!(app.toasts.iter().any(|t| t.text.contains("aktualisiert")));
        assert!(app.journal.recent(10).iter().any(|e| e.kind == JournalKind::Update));

        // zweiter Lauf: nichts Neues, keine Datenbank-Änderung
        app.updates.last_lines.clear();
        app.start_refresh(&ctx, true, false);
        wait_for_job(&mut app, &ctx);
        assert!(app.updates.last_lines.iter().any(|(_, t)| t.contains("aktuell")), "{:?}", app.updates.last_lines);

        // Zurücksetzen gibt es erst mit einem Vorgänger
        assert!(!app.updates.status.has_previous);
    }

    #[test]
    fn failing_update_is_reported_not_swallowed() {
        let (dir, mut app) = app();
        let ctx = Context::default();
        let key = crypto::generate_signing_key().unwrap();
        app.updates.key_input = crypto::encode_public(&key.verifying_key());
        app.add_update_key(0.0);
        app.settings.update_url = dir.path().join("gibt-es-nicht").display().to_string();
        app.start_refresh(&ctx, true, false);
        wait_for_job(&mut app, &ctx);
        assert!(matches!(app.update_health(sentinel_engine::journal::now_ts()), Health::Failed(_)));
        assert!(app.updates.last_lines.iter().any(|(err, _)| *err));
        assert!(app.toasts.iter().any(|t| t.kind == ToastKind::Error));
        assert!(app.journal.recent(10).iter().any(|e| e.title.contains("fehlgeschlagen")));
    }

    #[test]
    fn feeds_can_be_added_validated_and_removed() {
        let (_dir, mut app) = app();
        let ctx = Context::default();
        assert!(!app.add_feed(&ctx, FeedConfig::custom("Böse", "http://example.org/x.txt"), 0.0), "unsicheres HTTP wird abgelehnt");
        assert!(app.updates.feed_error.is_some() && app.settings.feeds.is_empty());
        // zwei Feeds mit gleichem Namen bekommen verschiedene Kennungen
        assert!(app.add_feed(&ctx, FeedConfig::custom("Liste", "http://127.0.0.1:9/a.txt"), 0.0));
        wait_for_job(&mut app, &ctx);
        assert!(app.add_feed(&ctx, FeedConfig::custom("Liste", "http://127.0.0.1:9/b.txt"), 0.0));
        wait_for_job(&mut app, &ctx);
        let ids: Vec<&str> = app.settings.feeds.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["liste", "liste-2"]);
        // Der Port ist nicht erreichbar → Fehler im Feed-Zustand, Schutz gilt als gestört
        assert!(matches!(app.update_health(sentinel_engine::journal::now_ts()), Health::Failed(_)));
        app.remove_feed(0, 0.0);
        assert_eq!(app.settings.feeds.len(), 1);
        assert_eq!(Settings::load(&app.paths.config_file()).feeds.len(), 1, "wird gespeichert");
    }
}
