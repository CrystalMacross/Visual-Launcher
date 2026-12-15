//! `update`, `feed` und `pack`: signierte Signatur-Updates, externe Feeds und das Veröffentlichen.

use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use sentinel_engine::journal::{Journal, format_ago, format_ts, now_ts};
use sentinel_engine::types::Category;
use sentinel_engine::update::crypto::{self, TrustStore, TrustedKey, pretty_key_id};
use sentinel_engine::update::feeds::{self, FeedConfig, FeedOutcome};
use sentinel_engine::update::manifest::format_version;
use sentinel_engine::update::pack::{self, PackOptions};
use sentinel_engine::update::refresh::{self, RefreshOptions, human_bytes};
use sentinel_engine::update::{UpdateEvent, updater};

use crate::App;

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct UpdateArgs {
    #[command(subcommand)]
    pub action: Option<UpdateAction>,
    /// Nur nachsehen, ob es etwas Neues gibt (Exit-Code 3 = Update verfügbar)
    #[arg(long)]
    pub check: bool,
    /// Quelle statt der gespeicherten verwenden (https://… oder ein Ordner)
    #[arg(long)]
    pub url: Option<String>,
    /// Neu installieren, auch wenn die Version schon da ist oder zurückgesetzt wurde
    #[arg(long)]
    pub force: bool,
    /// Externe Feeds nicht aktualisieren
    #[arg(long)]
    pub no_feeds: bool,
    /// Nur externe Feeds aktualisieren
    #[arg(long, conflicts_with = "no_feeds")]
    pub feeds_only: bool,
}

#[derive(Subcommand)]
pub enum UpdateAction {
    /// Stand der Signatur-Updates anzeigen
    Status,
    /// Einem Herausgeber vertrauen (öffentlicher Schlüssel, Base64 oder Hex)
    Trust {
        key: String,
        /// Bezeichnung des Schlüssels
        #[arg(long, default_value = "Eigener Schlüssel")]
        label: String,
    },
    /// Einen hinzugefügten Schlüssel entfernen (Schlüssel-ID)
    Untrust { id: String },
    /// Vertrauenswürdige Schlüssel anzeigen
    Keys,
    /// Das vorherige Paket wiederherstellen (die zurückgesetzte Version wird übersprungen)
    Rollback,
    /// Alle installierten Pakete entfernen (nur die eingebauten Regeln bleiben)
    Reset,
}

#[derive(Subcommand)]
pub enum FeedAction {
    /// Eingetragene Feeds anzeigen
    List,
    /// Feed hinzufügen: Name und URL, oder --preset malwarebazaar
    Add {
        /// Anzeigename (Treffer heißen „Feed.<Name>“)
        name: Option<String>,
        /// Adresse der Hash-Liste (https://…)
        url: Option<String>,
        /// Voreinstellung statt Name/URL (malwarebazaar)
        #[arg(long)]
        preset: Option<String>,
        /// Kategorie der Treffer (z. B. trojan, ransomware, miner)
        #[arg(long, default_value = "trojan")]
        category: String,
        /// Header für einen API-Schlüssel, z. B. Auth-Key
        #[arg(long)]
        auth_header: Option<String>,
    },
    /// Feed samt heruntergeladener Liste entfernen
    Remove { id: String },
    /// Feed aktivieren
    Enable { id: String },
    /// Feed deaktivieren (die Liste bleibt, wird aber nicht mehr aktualisiert)
    Disable { id: String },
    /// API-Schlüssel eines Feeds hinterlegen (liest eine Zeile von der Standardeingabe)
    Key {
        id: String,
        /// Gespeicherten Schlüssel löschen
        #[arg(long)]
        clear: bool,
    },
    /// Feeds jetzt laden
    Fetch {
        id: Option<String>,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum PackAction {
    /// Neuen Signierschlüssel erzeugen (nur für Herausgeber)
    Keygen {
        /// Zieldatei für den geheimen Schlüssel (wird nie überschrieben)
        #[arg(long)]
        out: PathBuf,
    },
    /// Öffentlichen Schlüssel einer Schlüsseldatei ausgeben (ohne Datei: Umgebungsvariable SENTINEL_SIGNING_KEY)
    Pubkey { file: Option<PathBuf> },
    /// Aus *.json- und *.hashes-Dateien ein signiertes Paket bauen
    Build {
        /// Ordner mit Regeldateien (*.json) und Hash-Listen (*.hashes)
        #[arg(long)]
        input: PathBuf,
        /// Ausgabeordner (wird auf den Server gelegt)
        #[arg(long)]
        out: PathBuf,
        /// Geheime Schlüsseldatei (oder Umgebungsvariable SENTINEL_SIGNING_KEY)
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long, default_value = "Sentinel Signaturen")]
        name: String,
        #[arg(long, default_value = "stable")]
        channel: String,
        /// Versionsnummer JJJJMMTTNN (Standard: heute, nächste freie Nummer)
        #[arg(long)]
        version: Option<u64>,
        /// So viele Tage gilt das Paket für neue Installationen
        #[arg(long, default_value_t = 14)]
        valid_days: u32,
        /// Kleinste Sentinel-Version, die das Paket versteht
        #[arg(long, default_value = "")]
        min_engine: String,
        #[arg(long, default_value = "")]
        notes: String,
    },
    /// Ein Paket so prüfen, wie ein Client es prüfen würde
    Verify {
        dir: PathBuf,
        /// Öffentlicher Schlüssel (sonst die eingerichteten vertrauenswürdigen Schlüssel)
        #[arg(long)]
        key: Option<String>,
    },
}

/// Exit-Code von `update --check`, wenn ein Update verfügbar ist.
const EXIT_UPDATE_AVAILABLE: i32 = 3;

impl App {
    fn journal(&self) -> Journal {
        Journal::open(self.paths.journal_file())
    }

    pub fn update(&self, args: UpdateArgs) -> Result<i32> {
        match args.action {
            Some(UpdateAction::Status) => self.update_status(),
            Some(UpdateAction::Trust { key, label }) => {
                let added = crypto::add_user_key(&self.paths, &key, &label)?;
                self.journal().append(
                    sentinel_engine::journal::JournalKind::Settings,
                    "Update-Schlüssel hinzugefügt",
                    format!("{} ({})", added.label, pretty_key_id(&added.id)),
                );
                println!("Schlüssel „{}“ ({}) wird jetzt für Updates vertraut.", added.label, pretty_key_id(&added.id));
                println!("Updates holen: sentinel-cli update");
                Ok(0)
            }
            Some(UpdateAction::Untrust { id }) => {
                if crypto::remove_user_key(&self.paths, &id)? {
                    println!("Schlüssel entfernt. Bereits installierte Pakete dieses Herausgebers werden nicht mehr geladen.");
                    Ok(0)
                } else {
                    bail!("Kein hinzugefügter Schlüssel mit dieser ID gefunden (siehe „update keys“)")
                }
            }
            Some(UpdateAction::Keys) => {
                let trust = TrustStore::load(&self.paths);
                if trust.is_empty() {
                    println!("Keine Schlüssel eingerichtet – Updates sind deaktiviert.");
                    println!("Hinzufügen: sentinel-cli update trust <ÖFFENTLICHER-SCHLÜSSEL>");
                }
                for k in trust.keys() {
                    println!("{}  {}{}", pretty_key_id(&k.id), k.label, if k.builtin { "  (eingebaut)" } else { "" });
                    println!("    {}", k.public_b64());
                }
                for w in &trust.warnings {
                    println!("  ! {w}");
                }
                Ok(0)
            }
            Some(UpdateAction::Rollback) => {
                let bad = updater::rollback(&self.paths)?;
                self.journal().append(
                    sentinel_engine::journal::JournalKind::Update,
                    "Signatur-Update zurückgesetzt",
                    format!("Version {} wird übersprungen", format_version(bad)),
                );
                println!("Vorheriges Paket wiederhergestellt. Version {} wird nicht erneut installiert.", format_version(bad));
                Ok(0)
            }
            Some(UpdateAction::Reset) => {
                updater::reset(&self.paths)?;
                println!("Installierte Pakete entfernt. Es gelten nur noch die eingebauten Regeln (und Ihre eigenen Dateien).");
                Ok(0)
            }
            None => self.update_now(args.check, args.url, args.force, args.no_feeds, args.feeds_only),
        }
    }

    fn update_now(&self, check: bool, url: Option<String>, force: bool, no_feeds: bool, feeds_only: bool) -> Result<i32> {
        let mut settings = self.settings();
        if let Some(url) = url {
            settings.update_url = url;
        }
        if TrustStore::load(&self.paths).is_empty() && !feeds_only {
            eprintln!("Hinweis: Es ist kein Signaturschlüssel eingerichtet – das signierte Update wird übersprungen.");
            eprintln!("         Schlüssel hinzufügen: sentinel-cli update trust <SCHLÜSSEL>");
        }
        let tty = std::io::stderr().is_terminal();
        let cancel = AtomicBool::new(false);
        let mut last_file = String::new();
        let mut on_event = |e: UpdateEvent| match e {
            UpdateEvent::Connecting => eprintln!("Verbinde mit {} …", settings.update_url),
            UpdateEvent::Verifying => eprintln!("Prüfe Signatur …"),
            UpdateEvent::Downloading { file, done, total } if tty && !file.is_empty() => {
                if file != last_file {
                    last_file = file.clone();
                }
                eprint!("\r\x1b[2KLade {last_file}: {} von {}", human_bytes(done), human_bytes(total));
                if done >= total {
                    eprintln!();
                }
            }
            UpdateEvent::Downloading { .. } => {}
            UpdateEvent::Installing => eprintln!("Prüfe und installiere …"),
            UpdateEvent::Feed { name } => eprintln!("Aktualisiere Feed „{name}“ …"),
        };
        let report = refresh::refresh_all(
            &self.paths,
            &settings,
            RefreshOptions { force, check_only: check, skip_feeds: no_feeds, skip_update: feeds_only },
            &cancel,
            &mut on_event,
        );
        report.log_to(&self.journal());
        for (is_error, line) in report.lines() {
            if is_error {
                eprintln!("Fehler: {line}");
            } else {
                println!("{line}");
            }
        }
        if report.update.is_none() && report.feeds.is_empty() && !feeds_only {
            println!("Nichts zu tun: kein Schlüssel eingerichtet und keine Feeds eingetragen.");
        }
        if report.has_errors() {
            return Ok(2);
        }
        if check && matches!(report.update, Some(Ok(sentinel_engine::update::UpdateOutcome::Available { .. }))) {
            return Ok(EXIT_UPDATE_AVAILABLE);
        }
        Ok(0)
    }

    fn update_status(&self) -> Result<i32> {
        let settings = self.settings();
        let status = updater::status(&self.paths);
        let now = now_ts();
        println!("Signatur-Updates");
        println!("  Quelle:              {}", settings.update_url);
        if !status.state.source.is_empty() && status.state.source != settings.update_url.trim().trim_end_matches('/') {
            println!("  Zuletzt verwendet:   {}", status.state.source);
        }
        println!(
            "  Automatisch:         {}",
            if settings.auto_update { format!("ja, alle {} Std.", settings.update_interval_hours.clamp(1, 168)) } else { "nein".into() }
        );
        if status.keys.is_empty() {
            println!("  Schlüssel:           keiner – Updates sind deaktiviert (sentinel-cli update trust <SCHLÜSSEL>)");
        } else {
            let list: Vec<String> = status.keys.iter().map(|k| format!("{} ({})", k.label, pretty_key_id(&k.id))).collect();
            println!("  Schlüssel:           {}", list.join(", "));
        }
        match &status.installed {
            Some(i) => {
                println!(
                    "  Installiert:         Version {} · Kanal {}{}",
                    format_version(i.version),
                    i.channel,
                    if i.fallback { " · VORHERIGES Paket (aktives beschädigt)" } else { "" }
                );
                println!("  Erstellt:            {} ({})", format_ts(i.created), format_ago(i.created, now));
                if let Some(until) = i.valid_until {
                    println!(
                        "  Gültig bis:          {}{}",
                        format_ts(until),
                        if until < now { "  – abgelaufen, Quelle liefert nichts Neues" } else { "" }
                    );
                }
                println!("  Signiert von:        {} ({})", i.key_label, pretty_key_id(&i.key_id));
                println!("  Dateien:             {}", i.files);
                if !i.notes.is_empty() {
                    println!("  Hinweis:             {}", i.notes);
                }
            }
            None => println!("  Installiert:         nichts – es gelten die eingebauten Regeln"),
        }
        println!("  Vorheriges Paket:    {}", if status.has_previous { "vorhanden (sentinel-cli update rollback)" } else { "keines" });
        if let Some(t) = status.state.last_attempt {
            println!("  Letzter Versuch:     {} ({})", format_ts(t), format_ago(t, now));
        }
        if let Some(t) = status.state.last_success {
            println!("  Letzter Erfolg:      {} ({})", format_ts(t), format_ago(t, now));
        }
        if let Some(e) = &status.state.last_error {
            println!("  Letzter Fehler:      {e}");
        }
        if !status.state.blocked_versions.is_empty() {
            let v: Vec<String> = status.state.blocked_versions.iter().map(|v| format_version(*v)).collect();
            println!("  Gesperrt:            {}", v.join(", "));
        }
        for w in &status.warnings {
            println!("  ! {w}");
        }
        println!("Externe Feeds: {} eingetragen (sentinel-cli feed list)", settings.feeds.len());
        Ok(0)
    }

    pub fn feed(&self, action: FeedAction) -> Result<i32> {
        enum Kind {
            Enable,
            Other,
        }
        let action_kind = if matches!(action, FeedAction::Enable { .. }) { Kind::Enable } else { Kind::Other };
        let mut settings = self.settings();
        let save = |s: &sentinel_engine::Settings| s.save(&self.paths.config_file()).context("Einstellungen konnten nicht gespeichert werden");
        let find = |s: &sentinel_engine::Settings, id: &str| {
            s.feeds.iter().position(|f| f.id == id).with_context(|| format!("Kein Feed mit der Kennung „{id}“ (siehe „feed list“)"))
        };
        match action {
            FeedAction::List => {
                if settings.feeds.is_empty() {
                    println!("Keine Feeds eingetragen. Beispiel: sentinel-cli feed add --preset malwarebazaar");
                }
                let meta = feeds::load_meta(&self.paths);
                let now = now_ts();
                for f in &settings.feeds {
                    let m = meta.get(&f.id);
                    println!("{}  {}  [{}]", f.id, f.name, if f.enabled { "aktiv" } else { "aus" });
                    println!("    {}", f.url);
                    match m.and_then(|m| m.last_update) {
                        Some(t) => {
                            println!("    {} Hashes · aktualisiert {} ({})", m.map(|m| m.hashes).unwrap_or(0), format_ts(t), format_ago(t, now))
                        }
                        None => println!("    noch nicht geladen"),
                    }
                    if !f.auth_header.is_empty() {
                        println!(
                            "    API-Schlüssel ({}): {}",
                            f.auth_header,
                            if feeds::has_secret(&self.paths, &f.id) { "hinterlegt" } else { "nicht hinterlegt" }
                        );
                    }
                    if let Some(e) = m.and_then(|m| m.error.as_ref()) {
                        println!("    Fehler: {e}");
                    }
                }
                Ok(0)
            }
            FeedAction::Add { name, url, preset, category, auth_header } => {
                let mut feed = match (preset.as_deref(), name, url) {
                    (Some("malwarebazaar"), _, _) => FeedConfig::malwarebazaar(),
                    (Some(other), _, _) => bail!("Unbekannte Voreinstellung „{other}“ (verfügbar: malwarebazaar)"),
                    (None, Some(name), Some(url)) => FeedConfig::custom(&name, &url),
                    _ => bail!("Name und URL angeben (feed add <NAME> <URL>) oder --preset malwarebazaar"),
                };
                feed.category =
                    serde_json::from_str::<Category>(&format!("\"{category}\"")).map_err(|_| anyhow::anyhow!("Unbekannte Kategorie „{category}“"))?;
                if let Some(h) = auth_header {
                    feed.auth_header = h;
                }
                feed.validate()?;
                if settings.feeds.iter().any(|f| f.id == feed.id) {
                    bail!("Ein Feed „{}“ ist schon eingetragen", feed.id);
                }
                println!("Feed „{}“ hinzugefügt. Hinweis: Externe Listen sind nicht signiert; die Echtheit stützt sich auf TLS.", feed.name);
                if !feed.auth_header.is_empty() {
                    println!("Falls der Dienst einen API-Schlüssel verlangt: sentinel-cli feed key {}", feed.id);
                }
                println!("Jetzt laden: sentinel-cli feed fetch {}", feed.id);
                settings.feeds.push(feed);
                save(&settings)?;
                Ok(0)
            }
            FeedAction::Remove { id } => {
                let i = find(&settings, &id)?;
                let feed = settings.feeds.remove(i);
                save(&settings)?;
                feeds::remove_data(&self.paths, &feed.id);
                println!("Feed „{}“ samt Liste entfernt.", feed.name);
                Ok(0)
            }
            FeedAction::Enable { id } | FeedAction::Disable { id } => {
                let enable = matches!(action_kind, Kind::Enable);
                let i = find(&settings, &id)?;
                settings.feeds[i].enabled = enable;
                save(&settings)?;
                println!("Feed „{}“ {}.", settings.feeds[i].name, if enable { "aktiviert" } else { "deaktiviert" });
                Ok(0)
            }
            FeedAction::Key { id, clear } => {
                let i = find(&settings, &id)?;
                if clear {
                    feeds::clear_secret(&self.paths, &id);
                    println!("API-Schlüssel gelöscht.");
                } else {
                    if settings.feeds[i].auth_header.is_empty() {
                        bail!("Dieser Feed sendet keinen API-Schlüssel (kein Header eingestellt)");
                    }
                    if std::io::stdin().is_terminal() {
                        eprint!("API-Schlüssel (Eingabe wird angezeigt): ");
                        std::io::stderr().flush().ok();
                    }
                    let mut line = String::new();
                    std::io::stdin().lock().take(1024).read_line(&mut line).context("Eingabe konnte nicht gelesen werden")?;
                    feeds::set_secret(&self.paths, &id, line.trim())?;
                    println!("API-Schlüssel gespeichert (Datei nur für Sie lesbar).");
                }
                Ok(0)
            }
            FeedAction::Fetch { id, force } => {
                let targets: Vec<&FeedConfig> = match &id {
                    Some(id) => vec![&settings.feeds[find(&settings, id)?]],
                    None => settings.feeds.iter().filter(|f| f.enabled).collect(),
                };
                if targets.is_empty() {
                    println!("Keine aktiven Feeds eingetragen.");
                    return Ok(0);
                }
                let cancel = AtomicBool::new(false);
                let mut failed = false;
                for f in targets {
                    eprintln!("Lade „{}“ …", f.name);
                    match feeds::refresh(&self.paths, f, force, &cancel) {
                        Ok(FeedOutcome::NotModified) => println!("{}: unverändert", f.name),
                        Ok(FeedOutcome::Updated { hashes, bytes }) => {
                            println!("{}: {hashes} Hashes ({} geladen)", f.name, human_bytes(bytes));
                            self.journal().append(
                                sentinel_engine::journal::JournalKind::Update,
                                format!("Feed „{}“ aktualisiert", f.name),
                                format!("{hashes} Hashes"),
                            );
                        }
                        Err(e) => {
                            failed = true;
                            eprintln!("Fehler: {e}");
                        }
                    }
                }
                Ok(if failed { 2 } else { 0 })
            }
        }
    }

    pub fn pack(&self, action: PackAction) -> Result<i32> {
        match action {
            PackAction::Keygen { out } => {
                let key = crypto::generate_signing_key()?;
                crypto::write_secret_key_file(&out, &key)?;
                let public = key.verifying_key();
                println!("Neuer Signierschlüssel erzeugt.");
                println!("  Geheime Schlüsseldatei: {}", out.display());
                println!("     → nur für Sie lesbar; sicher aufbewahren, niemals weitergeben oder einchecken.");
                println!("  Öffentlicher Schlüssel: {}", crypto::encode_public(&public));
                println!("  Schlüssel-ID:           {}", pretty_key_id(&crypto::key_id(&public)));
                println!();
                println!("Nutzer vertrauen diesem Herausgeber mit:");
                println!("  sentinel-cli update trust {}", crypto::encode_public(&public));
                println!("Fest einbauen: öffentlichen Schlüssel in crates/sentinel-engine/data/trusted_keys.json eintragen.");
                println!("CI: den Inhalt der Schlüsseldatei als Secret SENTINEL_SIGNING_KEY speichern.");
                Ok(0)
            }
            PackAction::Pubkey { file } => {
                let key = match (file, std::env::var("SENTINEL_SIGNING_KEY")) {
                    (Some(path), _) => crypto::read_secret_key_file(&path)?,
                    (None, Ok(text)) if !text.trim().is_empty() => crypto::parse_secret_key(&text)?,
                    _ => bail!("Schlüsseldatei angeben oder SENTINEL_SIGNING_KEY setzen"),
                };
                let public = key.verifying_key();
                println!("{}", crypto::encode_public(&public));
                eprintln!("Schlüssel-ID: {}", pretty_key_id(&crypto::key_id(&public)));
                Ok(0)
            }
            PackAction::Build { input, out, key, name, channel, version, valid_days, min_engine, notes } => {
                let signing = match (key, std::env::var("SENTINEL_SIGNING_KEY")) {
                    (Some(path), _) => crypto::read_secret_key_file(&path)?,
                    (None, Ok(text)) if !text.trim().is_empty() => crypto::parse_secret_key(&text)?,
                    _ => bail!("Schlüssel fehlt: --key <Datei> angeben oder SENTINEL_SIGNING_KEY setzen"),
                };
                let opts = PackOptions { name, channel, version, valid_days, min_engine, notes, now: now_ts() };
                let report = pack::build_pack(&input, &out, &signing, &opts)?;
                let m = &report.manifest;
                println!(
                    "Paket gebaut: Version {} · Kanal {} · {} Dateien · signiert mit {}",
                    format_version(m.version),
                    m.channel,
                    m.files.len(),
                    pretty_key_id(&report.key_id)
                );
                println!("  Gültig bis {}", m.valid_until.map(format_ts).unwrap_or_else(|| "unbegrenzt".into()));
                for f in &m.files {
                    println!("  · {:<36} {:>10} (entpackt {})", f.name, human_bytes(f.size), human_bytes(f.raw_size));
                }
                if !report.removed.is_empty() {
                    println!("  Entfernt (veraltet): {}", report.removed.join(", "));
                }
                println!("Ausgabe: {}", out.display());
                Ok(0)
            }
            PackAction::Verify { dir, key } => {
                let trust = match key {
                    Some(k) => TrustStore::from_keys(vec![TrustedKey::new("angegebener Schlüssel", crypto::parse_public_key(&k)?, false)]),
                    None => TrustStore::load(&self.paths),
                };
                let v = pack::verify_pack(&dir, &trust)?;
                let m = &v.manifest;
                println!(
                    "Paket in Ordnung: Version {} · Kanal {} · {} Dateien · {} entpackt",
                    format_version(m.version),
                    m.channel,
                    m.files.len(),
                    human_bytes(v.raw_bytes)
                );
                println!("  Signiert von {} ({})", v.key.label, pretty_key_id(&v.key.id));
                if let Some(t) = m.valid_until {
                    println!("  Gültig bis {}", format_ts(t));
                }
                Ok(0)
            }
        }
    }
}
