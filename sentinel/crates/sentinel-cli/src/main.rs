//! Sentinel-CLI – Kommandozeile für die Sentinel-Engine.
//!
//! Exit-Codes (wie clamscan): 0 = nichts gefunden, 1 = Bedrohung gefunden, 2 = Fehler.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

mod updates;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use sentinel_engine::journal::{Journal, JournalKind, Stats};
use sentinel_engine::quarantine::Quarantine;
use sentinel_engine::scanner::{self, ScanEvent, ScanRequest, ScanStatus};
use sentinel_engine::signatures::{self, SignatureDb};
use sentinel_engine::types::{Category, ScanKind, Verdict};
use sentinel_engine::{DataPaths, Engine, Sensitivity, Settings, targets, testfiles};

#[derive(Parser)]
#[command(name = "sentinel-cli", version, about = "Sentinel Antivirus – Kommandozeile")]
struct Cli {
    /// Datenordner (Standard: Benutzerdaten/Sentinel oder $SENTINEL_DATA_DIR)
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Level {
    Low,
    Normal,
    High,
    /// Heuristik komplett aus (nur Signaturen)
    Off,
}

#[derive(Subcommand)]
enum Cmd {
    /// Dateien oder Ordner scannen
    Scan {
        /// Pfade; ohne Angabe und ohne --quick/--full wird der aktuelle Ordner gescannt
        paths: Vec<PathBuf>,
        /// Schnellscan (Downloads, Desktop, Temp, Autostart, laufende Prozesse)
        #[arg(long, conflicts_with = "full")]
        quick: bool,
        /// Alle lokalen Laufwerke
        #[arg(long)]
        full: bool,
        /// Gefundene Bedrohungen in die Quarantäne verschieben
        #[arg(long)]
        quarantine: bool,
        /// Empfindlichkeit der Heuristik
        #[arg(long, value_enum)]
        level: Option<Level>,
        /// Archive nicht entpacken
        #[arg(long)]
        no_archives: bool,
        /// Ausnahme (Pfad, Dateiname oder *.endung); mehrfach möglich
        #[arg(long = "exclude")]
        exclude: Vec<String>,
        /// Ausgabe als JSON
        #[arg(long)]
        json: bool,
        /// Auch Details zu jedem Fund ausgeben
        #[arg(short, long)]
        verbose: bool,
    },
    /// Ordner in Echtzeit überwachen
    Watch {
        dirs: Vec<PathBuf>,
        /// Funde automatisch isolieren
        #[arg(long)]
        quarantine: bool,
    },
    /// Quarantäne verwalten
    Quarantine {
        #[command(subcommand)]
        action: QAction,
    },
    /// Signaturen anzeigen und importieren
    Sigs {
        #[command(subcommand)]
        action: SigAction,
    },
    /// Signatur-Updates: prüfen, installieren, Schlüssel, zurücksetzen
    Update(updates::UpdateArgs),
    /// Externe Hash-Feeds (z. B. MalwareBazaar) verwalten
    Feed {
        #[command(subcommand)]
        action: updates::FeedAction,
    },
    /// Für Herausgeber: Update-Pakete bauen, signieren und prüfen
    Pack {
        #[command(subcommand)]
        action: updates::PackAction,
    },
    /// SHA-256 einer Datei ausgeben
    Hash { file: PathBuf },
    /// Harmlose Testdatei schreiben (EICAR oder Sentinel-Test)
    Testfile {
        path: PathBuf,
        /// Eigene Sentinel-Testdatei statt EICAR
        #[arg(long)]
        sentinel: bool,
    },
}

#[derive(Subcommand)]
enum QAction {
    List,
    Restore {
        id: String,
        /// Zielpfad (Standard: Ursprungsort)
        #[arg(long)]
        to: Option<PathBuf>,
    },
    Delete {
        id: String,
    },
    Clear,
}

#[derive(Subcommand)]
enum SigAction {
    /// Geladene Regeln und Hash-Listen anzeigen
    Info,
    /// Hash-Liste (eine SHA-256 je Zeile, z. B. MalwareBazaar-Export) importieren
    Import {
        file: PathBuf,
        #[arg(long, default_value = "Importierte Liste")]
        name: String,
        /// Kategorie der Treffer (z. B. trojan, ransomware, miner)
        #[arg(long, default_value = "trojan")]
        category: String,
    },
}

struct App {
    paths: DataPaths,
}

fn main() {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("Fehler: {e:#}");
            std::process::exit(2);
        }
    }
}

fn run(cli: Cli) -> Result<i32> {
    let paths = cli.data_dir.map(DataPaths::at).unwrap_or_else(DataPaths::default_location);
    paths.ensure().ok();
    let app = App { paths };
    match cli.command {
        Cmd::Scan { paths, quick, full, quarantine, level, no_archives, exclude, json, verbose } => {
            app.scan(paths, quick, full, quarantine, level, no_archives, exclude, json, verbose)
        }
        Cmd::Watch { dirs, quarantine } => app.watch(dirs, quarantine),
        Cmd::Quarantine { action } => app.quarantine(action),
        Cmd::Sigs { action } => app.sigs(action),
        Cmd::Update(args) => app.update(args),
        Cmd::Feed { action } => app.feed(action),
        Cmd::Pack { action } => app.pack(action),
        Cmd::Hash { file } => {
            let h = sentinel_engine::hashing::sha256_file(&file).with_context(|| file.display().to_string())?;
            println!("{}  {}", sentinel_engine::hashing::to_hex(&h), file.display());
            Ok(0)
        }
        Cmd::Testfile { path, sentinel } => {
            if sentinel {
                testfiles::write_sentinel_test(&path)?;
            } else {
                testfiles::write_eicar(&path)?;
            }
            println!("Testdatei geschrieben: {}", path.display());
            println!("Sie ist harmlos, wird aber von Virenscannern als Fund gemeldet.");
            Ok(0)
        }
    }
}

fn color(enabled: bool, code: &str, text: &str) -> String {
    if enabled { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
}

impl App {
    fn settings(&self) -> Settings {
        Settings::load(&self.paths.config_file())
    }

    fn db(&self) -> Arc<SignatureDb> {
        Arc::new(SignatureDb::load_for(&self.paths))
    }

    #[allow(clippy::too_many_arguments)]
    fn scan(
        &self,
        paths: Vec<PathBuf>,
        quick: bool,
        full: bool,
        quarantine: bool,
        level: Option<Level>,
        no_archives: bool,
        exclude: Vec<String>,
        json: bool,
        verbose: bool,
    ) -> Result<i32> {
        let mut settings = self.settings();
        match level {
            Some(Level::Low) => settings.sensitivity = Sensitivity::Low,
            Some(Level::Normal) => settings.sensitivity = Sensitivity::Normal,
            Some(Level::High) => settings.sensitivity = Sensitivity::High,
            Some(Level::Off) => settings.heuristics = false,
            None => {}
        }
        if no_archives {
            settings.scan_archives = false;
        }
        settings.exclusions.extend(exclude);
        // Eigene Daten (Regeldateien, Quarantäne) werden nie gescannt.
        settings.exclusions.push(self.paths.root().display().to_string());

        let db = self.db();
        for w in &db.info().warnings {
            eprintln!("Hinweis: {w}");
        }
        let engine = Arc::new(Engine::new(db, settings));

        let (kind, roots, extra) = if quick {
            (ScanKind::Quick, targets::quick_scan_roots(), {
                let mut e = targets::running_process_images();
                e.extend(targets::autostart_executables());
                e
            })
        } else if full {
            (ScanKind::Full, targets::full_scan_roots(), Vec::new())
        } else {
            let roots = if paths.is_empty() { vec![PathBuf::from(".")] } else { paths };
            (ScanKind::Custom, roots, Vec::new())
        };

        let tty = std::io::stderr().is_terminal() && !json;
        let handle = scanner::start(engine.clone(), ScanRequest { kind, roots, extra_files: extra }, None);
        let qdir = self.paths.quarantine_dir();
        let q = if quarantine { Some(Quarantine::open(&qdir)?) } else { None };
        let journal = Journal::open(self.paths.journal_file());
        let mut quarantined = 0usize;
        let mut quarantine_failed = 0usize;
        let mut printed_threats = Vec::new();

        let summary = loop {
            match handle.events.recv_timeout(Duration::from_secs(3600)) {
                Ok(ScanEvent::Progress(p)) if tty => {
                    let cur = p.current.as_ref().map(|c| c.display().to_string()).unwrap_or_default();
                    let cur: String = cur.chars().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect();
                    eprint!("\r\x1b[2K{} Dateien · {} Funde · {}", p.files_done, p.threats, cur);
                }
                Ok(ScanEvent::Detection(d)) => {
                    if tty {
                        eprint!("\r\x1b[2K");
                    }
                    if !json {
                        let (code, label) = match d.verdict {
                            Verdict::Malicious => ("1;31", "SCHÄDLICH "),
                            Verdict::Suspicious => ("1;33", "VERDÄCHTIG"),
                            Verdict::Clean => ("0", "SAUBER    "),
                        };
                        println!(
                            "{} {}  {}  [{}]",
                            color(std::io::stdout().is_terminal(), code, label),
                            d.display_path(),
                            d.name,
                            d.category.label()
                        );
                        if verbose {
                            for r in &d.reasons {
                                println!("             · {r}");
                            }
                            println!("             · SHA-256 {}", d.sha256);
                        }
                    }
                    if let Some(q) = &q
                        && !printed_threats.contains(&d.path)
                    {
                        printed_threats.push(d.path.clone());
                        match q.add(&d.path, &d) {
                            Ok(item) => {
                                quarantined += 1;
                                journal.append(JournalKind::Quarantine, format!("{} isoliert", d.name), d.path.display().to_string());
                                if !json {
                                    println!("             → in Quarantäne verschoben (ID {})", item.id);
                                }
                            }
                            Err(e) => {
                                quarantine_failed += 1;
                                eprintln!("             → Quarantäne fehlgeschlagen: {e}");
                            }
                        }
                    }
                }
                Ok(ScanEvent::Finished(s)) => break s,
                Ok(_) => {}
                Err(_) => anyhow::bail!("Scan antwortet nicht mehr"),
            }
        };
        if tty {
            eprint!("\r\x1b[2K");
        }

        journal.append(
            JournalKind::Scan,
            format!("{} {}", summary.kind.label(), if summary.status == ScanStatus::Completed { "abgeschlossen" } else { "abgebrochen" }),
            format!("{} Dateien, {} Funde", summary.files_scanned, summary.threats),
        );
        let mut stats = Stats::load(&self.paths.state_file());
        stats.record_scan(&summary);
        let _ = stats.save(&self.paths.state_file());

        if json {
            println!("{}", serde_json::to_string_pretty(&summary)?);
        } else {
            println!();
            println!("----------- Scan-Zusammenfassung -----------");
            println!("Art:                 {}", summary.kind.label());
            println!("Gescannte Dateien:   {}", summary.files_scanned);
            println!("Übersprungen:        {}", summary.files_skipped);
            println!("Daten gescannt:      {:.1} MB", summary.bytes_scanned as f64 / 1_048_576.0);
            println!("Funde (Dateien):     {}", summary.threats);
            if q.is_some() {
                println!("Isoliert:            {quarantined} (fehlgeschlagen: {quarantine_failed})");
            }
            println!("Fehler:              {}", summary.errors);
            println!("Dauer:               {:.1} s", summary.duration.as_secs_f64());
            if verbose {
                for e in summary.error_samples.iter().take(10) {
                    println!("  Fehler: {e}");
                }
            }
        }
        Ok(if summary.threats > 0 { 1 } else { 0 })
    }

    fn watch(&self, dirs: Vec<PathBuf>, quarantine: bool) -> Result<i32> {
        use sentinel_engine::realtime::{self, RealtimeEvent};
        let settings = self.settings();
        let dirs = if dirs.is_empty() {
            if settings.watch_dirs.is_empty() { targets::default_watch_dirs() } else { settings.watch_dirs.clone() }
        } else {
            dirs
        };
        let mut settings = settings;
        settings.exclusions.push(self.paths.root().display().to_string());
        let engine = Arc::new(Engine::new(self.db(), settings));
        let q = Arc::new(Quarantine::open(self.paths.quarantine_dir())?);
        let guard = realtime::start(engine, Some(q), dirs, quarantine, None)?;
        println!("Echtzeitschutz aktiv – Strg+C beendet.");
        while let Ok(ev) = guard.events.recv() {
            match ev {
                RealtimeEvent::Started { dirs } => {
                    for d in dirs {
                        println!("Überwache {}", d.display());
                    }
                }
                RealtimeEvent::Scanned { path } => println!("  sauber    {}", path.display()),
                RealtimeEvent::Detected { detection, quarantined, error } => {
                    println!("  GEFUNDEN  {}  [{}]", detection.display_path(), detection.name);
                    if let Some(item) = quarantined {
                        println!("            → isoliert (ID {})", item.id);
                    }
                    if let Some(e) = error {
                        println!("            → Isolierung fehlgeschlagen: {e}");
                    }
                }
                RealtimeEvent::WatchError(e) => eprintln!("Überwachungsfehler: {e}"),
            }
        }
        Ok(0)
    }

    fn quarantine(&self, action: QAction) -> Result<i32> {
        let q = Quarantine::open(self.paths.quarantine_dir())?;
        let journal = Journal::open(self.paths.journal_file());
        match action {
            QAction::List => {
                let items = q.list();
                if items.is_empty() {
                    println!("Die Quarantäne ist leer.");
                }
                for i in items {
                    println!(
                        "{}  {}  {}  [{}]  {} Bytes  {}",
                        i.id,
                        sentinel_engine::journal::format_ts(i.quarantined_at),
                        i.detection_name,
                        i.category.label(),
                        i.size,
                        i.original_path.display()
                    );
                }
            }
            QAction::Restore { id, to } => {
                let p = q.restore(&id, to.as_deref())?;
                journal.append(JournalKind::Restore, "Datei wiederhergestellt", p.display().to_string());
                println!("Wiederhergestellt: {}", p.display());
            }
            QAction::Delete { id } => {
                q.delete(&id)?;
                journal.append(JournalKind::Delete, "Quarantäne-Eintrag gelöscht", id);
                println!("Gelöscht.");
            }
            QAction::Clear => println!("{} Einträge endgültig gelöscht.", q.clear()?),
        }
        Ok(0)
    }

    fn sigs(&self, action: SigAction) -> Result<i32> {
        match action {
            SigAction::Info => {
                use sentinel_engine::signatures::Origin;
                let db = SignatureDb::load_for(&self.paths);
                let info = db.info();
                println!("Basis-Regeln:    Version {}", info.version);
                if let Some(f) = &info.feed {
                    println!(
                        "Signatur-Update: Version {} · Kanal {} · {} Regeln, {} Hashes{}",
                        sentinel_engine::update::manifest::format_version(f.version),
                        f.channel,
                        f.rules,
                        f.hashes,
                        if f.fallback { " · VORHERIGES Paket" } else { "" }
                    );
                } else {
                    println!("Signatur-Update: keines installiert (sentinel-cli update)");
                }
                println!("Regeln gesamt:   {}", info.rule_count);
                println!("Hashes gesamt:   {}", info.hash_count);
                println!("Ausnahmen:       {}", info.allow_count);
                println!("Ordner für eigene Signaturen: {}", self.paths.signatures_dir().display());
                for s in &info.sources {
                    let origin = match s.origin {
                        Origin::Builtin => "eingebaut",
                        Origin::Feed => "Update",
                        Origin::External => "Feed",
                        Origin::User => "eigene",
                    };
                    println!("  · {origin:<9} {:<40} {:>5} Regeln, {:>9} Hashes", s.name, s.rules, s.hashes);
                }
                for w in &info.warnings {
                    println!("  ! {w}");
                }
            }
            SigAction::Import { file, name, category } => {
                let text = std::fs::read_to_string(&file).with_context(|| file.display().to_string())?;
                let cat: Category =
                    serde_json::from_str(&format!("\"{category}\"")).map_err(|_| anyhow::anyhow!("Unbekannte Kategorie „{category}“"))?;
                let (normalized, n) = signatures::normalize_hash_list(&text, &name, cat);
                anyhow::ensure!(n > 0, "In der Datei wurde kein SHA-256-Hash gefunden");
                let dir = self.paths.signatures_dir();
                std::fs::create_dir_all(&dir)?;
                let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "import".into());
                let target: PathBuf = Path::new(&dir).join(format!("{stem}.hashes"));
                std::fs::write(&target, normalized)?;
                println!("{n} Hashes importiert → {}", target.display());
            }
        }
        Ok(0)
    }
}
