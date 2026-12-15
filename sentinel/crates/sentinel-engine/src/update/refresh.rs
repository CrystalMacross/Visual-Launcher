//! Alles auf einmal aktualisieren: signiertes Paket und externe Feeds – für CLI, GUI und den
//! Hintergrunddienst gleichermaßen.

use std::sync::atomic::AtomicBool;

use super::crypto::TrustStore;
use super::error::{UpdateError, UpdateResult};
use super::feeds::{self, FeedOutcome};
use super::manifest::format_version;
use super::source::open_source;
use super::store::FeedStore;
use super::updater::{UpdateEvent, UpdateOptions, UpdateOutcome, run_update};
use crate::config::Settings;
use crate::journal::{Journal, JournalKind};
use crate::paths::DataPaths;

#[derive(Debug, Clone, Copy, Default)]
pub struct RefreshOptions {
    pub force: bool,
    /// Nur nachsehen (kein Download, keine Feeds).
    pub check_only: bool,
    /// Externe Feeds überspringen.
    pub skip_feeds: bool,
    /// Signiertes Paket überspringen (nur Feeds).
    pub skip_update: bool,
}

#[derive(Debug)]
pub struct RefreshReport {
    /// `None`: übersprungen (kein Schlüssel eingerichtet oder abgewählt).
    pub update: Option<UpdateResult<UpdateOutcome>>,
    /// Gleicher Fehler wie beim letzten Versuch (wird nicht erneut protokolliert).
    pub update_error_repeated: bool,
    /// `(Anzeigename, Ergebnis)` je Feed.
    pub feeds: Vec<(String, UpdateResult<FeedOutcome>)>,
}

impl RefreshReport {
    /// Muss die Signatur-Datenbank neu geladen werden?
    pub fn changed(&self) -> bool {
        matches!(self.update, Some(Ok(UpdateOutcome::Installed { .. })))
            || self.feeds.iter().any(|(_, r)| matches!(r, Ok(FeedOutcome::Updated { .. })))
    }

    pub fn has_errors(&self) -> bool {
        matches!(self.update, Some(Err(ref e)) if !matches!(e, UpdateError::Cancelled))
            || self.feeds.iter().any(|(_, r)| matches!(r, Err(e) if !matches!(e, UpdateError::Cancelled)))
    }

    pub fn cancelled(&self) -> bool {
        matches!(self.update, Some(Err(UpdateError::Cancelled))) || self.feeds.iter().any(|(_, r)| matches!(r, Err(UpdateError::Cancelled)))
    }

    /// Menschenlesbare Zeilen: `(ist_fehler, Text)`.
    pub fn lines(&self) -> Vec<(bool, String)> {
        let mut out = Vec::new();
        match &self.update {
            None => {}
            Some(Ok(o)) => out.push((false, describe_outcome(o))),
            Some(Err(UpdateError::Cancelled)) => out.push((false, "Abgebrochen".to_string())),
            Some(Err(e)) => out.push((true, format!("Signatur-Update: {e}"))),
        }
        for (name, r) in &self.feeds {
            match r {
                Ok(FeedOutcome::NotModified) => out.push((false, format!("Feed {name}: unverändert"))),
                Ok(FeedOutcome::Updated { hashes, .. }) => out.push((false, format!("Feed {name}: {hashes} Hashes aktualisiert"))),
                Err(UpdateError::Cancelled) => {}
                Err(e) => out.push((true, format!("Feed {name}: {e}"))),
            }
        }
        out
    }

    /// Schreibt Neuerungen und neue Fehler ins Protokoll. Unveränderte Ergebnisse und
    /// wiederholte Fehler bleiben still, damit ein Hintergrunddienst das Protokoll nicht füllt.
    pub fn log_to(&self, journal: &Journal) {
        match &self.update {
            Some(Ok(o @ UpdateOutcome::Installed { .. })) => journal.append(JournalKind::Update, "Signaturen aktualisiert", describe_outcome(o)),
            Some(Err(e)) if !matches!(e, UpdateError::Cancelled) && !self.update_error_repeated => {
                journal.append(JournalKind::Update, "Signatur-Update fehlgeschlagen", e.to_string())
            }
            _ => {}
        }
        for (name, r) in &self.feeds {
            match r {
                Ok(FeedOutcome::Updated { hashes, .. }) => {
                    journal.append(JournalKind::Update, format!("Feed „{name}“ aktualisiert"), format!("{hashes} Hashes"))
                }
                Err(e) if !matches!(e, UpdateError::Cancelled) => {
                    journal.append(JournalKind::Update, format!("Feed „{name}“ fehlgeschlagen"), e.to_string())
                }
                _ => {}
            }
        }
    }
}

pub fn describe_outcome(o: &UpdateOutcome) -> String {
    match o {
        UpdateOutcome::UpToDate { version } => format!("Signaturen sind aktuell (Version {})", format_version(*version)),
        UpdateOutcome::Skipped { version } => format!("Version {} wurde zurückgesetzt und wird übersprungen", format_version(*version)),
        UpdateOutcome::Available { version, files, bytes } => {
            format!("Neue Version {} verfügbar ({}, {})", format_version(*version), plural_files(*files), human_bytes(*bytes))
        }
        UpdateOutcome::Installed { from, to, files_downloaded, bytes_downloaded, rules, hashes } => {
            let from = from.map(|v| format!("{} → ", format_version(v))).unwrap_or_default();
            format!(
                "Version {from}{} installiert: {rules} Regeln, {hashes} Hashes ({}, {} geladen)",
                format_version(*to),
                plural_files(*files_downloaded),
                human_bytes(*bytes_downloaded)
            )
        }
    }
}

fn plural_files(n: usize) -> String {
    if n == 1 { "1 Datei".to_string() } else { format!("{n} Dateien") }
}

pub fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{n} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}

/// Aktualisiert das signierte Paket (wenn ein Schlüssel eingerichtet ist) und alle aktiven Feeds.
pub fn refresh_all(
    paths: &DataPaths,
    settings: &Settings,
    opts: RefreshOptions,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(UpdateEvent),
) -> RefreshReport {
    let store = FeedStore::new(paths);
    let previous_error = store.load_state().last_error;

    let trust = TrustStore::load(paths);
    let update = if opts.skip_update || trust.is_empty() {
        None
    } else {
        Some(open_source(&settings.update_url).and_then(|source| {
            run_update(paths, &trust, source.as_ref(), UpdateOptions { check_only: opts.check_only, force: opts.force }, cancel, on_event)
        }))
    };
    let update_error_repeated = matches!(&update, Some(Err(e)) if previous_error.as_deref() == Some(e.to_string().as_str()));

    let mut feed_results = Vec::new();
    if !opts.skip_feeds && !opts.check_only {
        for feed in settings.feeds.iter().filter(|f| f.enabled) {
            on_event(UpdateEvent::Feed { name: feed.name.clone() });
            feed_results.push((feed.name.clone(), feeds::refresh(paths, feed, opts.force, cancel)));
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
        }
    }
    RefreshReport { update, update_error_repeated, feeds: feed_results }
}

/// Wann ist die nächste automatische Aktualisierung fällig (Unix-Sekunden)? `None`, wenn es nichts zu
/// tun gibt (Automatik aus, kein Schlüssel und keine Feeds). Nach einem Fehler wird früher (nach
/// höchstens 30 Minuten) erneut versucht.
pub fn next_due(paths: &DataPaths, settings: &Settings) -> Option<i64> {
    if !settings.auto_update {
        return None;
    }
    let interval = settings.update_interval_secs();
    let retry = interval.min(30 * 60);
    let mut due: Option<i64> = None;
    let mut consider = |last_attempt: Option<i64>, failed: bool| {
        let t = last_attempt.map(|t| t + if failed { retry } else { interval }).unwrap_or(0);
        due = Some(due.map_or(t, |d| d.min(t)));
    };
    if !TrustStore::load(paths).is_empty() {
        let state = FeedStore::new(paths).load_state();
        consider(state.last_attempt, state.last_error.is_some());
    }
    if settings.feeds.iter().any(|f| f.enabled) {
        let meta = feeds::load_meta(paths);
        for feed in settings.feeds.iter().filter(|f| f.enabled) {
            let m = meta.get(&feed.id);
            consider(m.and_then(|m| m.last_attempt), m.is_some_and(|m| m.error.is_some()));
        }
    }
    due
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::crypto;
    use crate::update::feeds::FeedConfig;

    #[test]
    fn bytes_are_human_readable() {
        assert_eq!(human_bytes(12), "12 B");
        assert_eq!(human_bytes(2048), "2.0 KB");
        assert_eq!(human_bytes(5 * 1024 * 1024 + 512 * 1024), "5.5 MB");
    }

    #[test]
    fn nothing_to_do_without_keys_and_feeds() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let settings = Settings::default();
        assert_eq!(next_due(&paths, &settings), None, "ohne Schlüssel und Feeds gibt es nichts zu tun – und keinen Netzwerkverkehr");
        let report = refresh_all(&paths, &settings, RefreshOptions::default(), &AtomicBool::new(false), &mut |_| {});
        assert!(report.update.is_none() && report.feeds.is_empty() && !report.changed() && !report.has_errors());
    }

    #[test]
    fn schedule_follows_interval_and_retries_failures_sooner() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let key = crypto::generate_signing_key().unwrap();
        crypto::add_user_key(&paths, &crypto::encode_public(&key.verifying_key()), "t").unwrap();
        let settings = Settings { update_interval_hours: 6, ..Settings::default() };
        assert_eq!(next_due(&paths, &settings), Some(0), "noch nie versucht → sofort fällig");

        let store = FeedStore::new(&paths);
        store.update_state(|s| s.last_attempt = Some(1_000_000));
        assert_eq!(next_due(&paths, &settings), Some(1_000_000 + 6 * 3600));
        store.update_state(|s| s.last_error = Some("offline".into()));
        assert_eq!(next_due(&paths, &settings), Some(1_000_000 + 1800), "nach Fehlern früher erneut versuchen");
        assert_eq!(next_due(&paths, &Settings { auto_update: false, ..settings.clone() }), None);

        // Feeds zählen mit
        let with_feed = Settings { feeds: vec![FeedConfig::malwarebazaar()], ..settings };
        assert_eq!(next_due(&paths, &with_feed), Some(0), "der neue Feed wurde noch nie geladen");
    }

    #[test]
    fn reports_summarize_results() {
        let ok = RefreshReport {
            update: Some(Ok(UpdateOutcome::Installed {
                from: Some(2026121501),
                to: 2026121502,
                files_downloaded: 1,
                bytes_downloaded: 2048,
                rules: 3,
                hashes: 40,
            })),
            update_error_repeated: false,
            feeds: vec![("Test".into(), Ok(FeedOutcome::Updated { hashes: 9, bytes: 1 })), ("Zwei".into(), Err(UpdateError::Other("kaputt".into())))],
        };
        assert!(ok.changed() && ok.has_errors() && !ok.cancelled());
        let lines = ok.lines();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].1.contains("2026-12-15 #01 → 2026-12-15 #02") && !lines[0].0);
        assert!(lines[2].0 && lines[2].1.contains("Zwei") && lines[2].1.contains("kaputt"));

        let dir = tempfile::tempdir().unwrap();
        let journal = Journal::open(dir.path().join("j.jsonl"));
        ok.log_to(&journal);
        assert_eq!(journal.recent(10).len(), 3);
        // wiederholter Fehler wird nicht noch einmal protokolliert
        let repeat = RefreshReport { update: Some(Err(UpdateError::Busy)), update_error_repeated: true, feeds: vec![] };
        let before = journal.recent(100).len();
        repeat.log_to(&journal);
        assert_eq!(journal.recent(100).len(), before);
    }
}
