use egui::{Align, Color32, Id, Layout, Sense, Ui, vec2};
use sentinel_engine::journal::format_ts;
use sentinel_engine::scanner::ScanStatus;
use sentinel_engine::types::{ScanKind, Verdict};
use sentinel_engine::{targets, testfiles};

use crate::app::{ConfirmAction, DialogKind, ResultRow, RowState, SentinelApp, ToastKind, file_name};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

#[derive(Clone, Copy)]
enum RowAction {
    Quarantine,
    Ignore,
    Delete,
    Allow,
}

impl SentinelApp {
    pub fn page_scan(&mut self, ui: &mut Ui) {
        widgets::heading(ui, "Scan");
        widgets::subtitle(ui, "Prüfe dein Gerät auf Schadsoftware – gezielt oder vollständig.");
        ui.add_space(18.0);

        if self.running.is_some() {
            self.scan_running(ui);
            return;
        }
        self.scan_setup(ui);
        ui.add_space(16.0);
        if self.last_summary.is_some() {
            self.scan_results(ui);
            ui.add_space(16.0);
        }
        self.try_card(ui);
    }

    // ---------------------------------------------------------------- Einrichtung

    fn scan_setup(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut start = false;
        let mut open: Option<DialogKind> = None;
        let mut remove: Option<usize> = None;
        let mut add_typed = false;
        let kinds = [ScanKind::Quick, ScanKind::Full, ScanKind::Custom];

        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::segmented(ui, &mut self.scan_choice, &["Schnellscan", "Vollständiger Scan", "Benutzerdefiniert"]);
            ui.add_space(16.0);
            match self.scan_choice {
                0 => {
                    widgets::secondary(
                        ui,
                        "Prüft laufende Prozesse, Autostart-Programme und die Ordner, in denen sich Schadsoftware am häufigsten versteckt.",
                    );
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        widgets::chip(ui, "Laufende Prozesse", theme::CYAN);
                        widgets::chip(ui, "Autostart", theme::CYAN);
                        let mut seen = std::collections::HashSet::new();
                        for r in targets::quick_scan_roots() {
                            let name = file_name(&r);
                            if seen.insert(name.to_lowercase()) {
                                widgets::chip(ui, &name, theme::BLUE);
                            }
                        }
                    });
                }
                1 => {
                    widgets::secondary(
                        ui,
                        "Prüft alle lokalen Laufwerke vollständig. Je nach Datenmenge kann das einige Zeit dauern – du kannst den Scan jederzeit pausieren.",
                    );
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for r in targets::full_scan_roots() {
                            widgets::chip(ui, &r.display().to_string(), theme::BLUE);
                        }
                    });
                }
                _ => {
                    widgets::secondary(ui, "Wähle Ordner oder Dateien aus – oder ziehe sie einfach in dieses Fenster.");
                    ui.add_space(10.0);
                    if self.custom_paths.is_empty() {
                        widgets::info_note(
                            ui,
                            theme::icons::DOWNLOAD_SIMPLE,
                            "Noch nichts ausgewählt. Ordner oder Dateien hierher ziehen oder unten hinzufügen.",
                            theme::CYAN,
                        );
                    }
                    for (i, p) in self.custom_paths.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let icon = if p.is_dir() { theme::icons::FOLDER_SIMPLE } else { theme::icons::FILE };
                            widgets::icon_badge(ui, 34.0, icon, theme::BLUE);
                            ui.label(
                                egui::RichText::new(util::shorten_middle(&p.display().to_string(), 70))
                                    .font(theme::mono(12.5))
                                    .color(theme::TEXT_SECONDARY),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::icon_button(ui, theme::icons::X, Kind::Ghost, true).clicked() {
                                    remove = Some(i);
                                }
                            });
                        });
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 480.0).clamp(140.0, 520.0);
                        let r = widgets::text_input(ui, "scan_path", &mut self.path_input, "Pfad eingeben …", w);
                        if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                            || widgets::button(ui, "Hinzufügen", Some(theme::icons::PLUS), Kind::Secondary).clicked()
                        {
                            add_typed = true;
                        }
                        if widgets::button(ui, "Ordner …", Some(theme::icons::FOLDER_OPEN), Kind::Secondary).clicked() {
                            open = Some(DialogKind::ScanFolder);
                        }
                        if widgets::button(ui, "Dateien …", Some(theme::icons::FILE), Kind::Secondary).clicked() {
                            open = Some(DialogKind::ScanFile);
                        }
                    });
                }
            }
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                let kind = kinds[self.scan_choice.min(2)];
                let enabled = self.scan_choice != 2 || !self.custom_paths.is_empty();
                let label = format!("{} starten", kind.label());
                if widgets::button_ex(ui, &label, Some(theme::icons::PLAY), Kind::Primary, enabled, Some(190.0)).clicked() {
                    start = true;
                }
                if self.settings.heuristics {
                    widgets::secondary(ui, format!("Heuristik: {}", self.settings.sensitivity.label()));
                }
            });
        });

        if add_typed {
            let t = self.path_input.trim().trim_matches('"').to_string();
            if !t.is_empty() {
                let p = std::path::PathBuf::from(t);
                if p.exists() {
                    if !self.custom_paths.contains(&p) {
                        self.custom_paths.push(p);
                    }
                    self.path_input.clear();
                } else {
                    let now = ctx.input(|i| i.time);
                    self.toast(ToastKind::Warning, "Dieser Pfad existiert nicht.", now);
                }
            }
        }
        if let Some(i) = remove {
            self.custom_paths.remove(i);
        }
        if let Some(k) = open {
            self.open_dialog(&ctx, k);
        }
        if start {
            self.start_scan(&ctx, kinds[self.scan_choice.min(2)]);
        }
    }

    // ---------------------------------------------------------------- laufender Scan

    fn scan_running(&mut self, ui: &mut Ui) {
        let now = ui.ctx().input(|i| i.time);
        let (kind, progress, paused, live) = {
            let run = self.running.as_ref().expect("Scan läuft");
            (run.kind, run.progress.clone(), run.handle.is_paused(), run.detections.clone())
        };
        let fraction = progress.as_ref().and_then(|p| p.fraction());
        let fraction_anim = fraction.map(|f| ui.ctx().animate_value_with_time(Id::unique("scan_ring"), f, 0.3));
        let mut pause_toggle = false;
        let mut cancel = false;

        widgets::card(ui, GlassStyle::card().with_radius(34.0), 28.0, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 30.0;
                let (ring_rect, _) = ui.allocate_exact_size(vec2(190.0, 190.0), Sense::hover());
                let c = ring_rect.center();
                let (ring_a, ring_b) = if live.is_empty() { (theme::BLUE, theme::CYAN) } else { (theme::ORANGE, theme::RED) };
                if paused {
                    widgets::progress_ring(ui.painter(), c, 84.0, 9.0, Some(fraction_anim.unwrap_or(0.0)), theme::ORANGE, theme::ORANGE, now);
                } else {
                    widgets::progress_ring(ui.painter(), c, 84.0, 9.0, fraction_anim, ring_a, ring_b, now);
                }
                let big = match fraction {
                    Some(f) => format!("{} %", (f * 100.0).round() as u32),
                    None => "…".to_string(),
                };
                ui.painter().text(c - vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, big, theme::display(34.0), theme::TEXT);
                let stage = progress.as_ref().map(|p| p.stage.label()).unwrap_or("Vorbereitung");
                ui.painter().text(
                    c + vec2(0.0, 26.0),
                    egui::Align2::CENTER_CENTER,
                    if paused { "Pausiert" } else { stage },
                    theme::regular(12.5),
                    theme::TEXT_SECONDARY,
                );

                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("{} {}", kind.label(), if paused { "pausiert" } else { "läuft" }))
                            .font(theme::display(26.0))
                            .color(theme::TEXT),
                    );
                    let path_text = progress
                        .as_ref()
                        .and_then(|p| p.current.as_ref())
                        .map(|c| util::shorten_middle(&c.display().to_string(), ((ui.available_width() / 7.4) as usize).clamp(24, 110)))
                        .unwrap_or_else(|| "Dateien werden gesammelt …".into());
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new(path_text).font(theme::mono(12.5)).color(theme::TEXT_TERTIARY));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 34.0;
                        let (files, threats, errors, secs, rate, bytes) = match &progress {
                            Some(p) => (p.files_done, p.threats, p.errors, p.elapsed, p.files_per_second(), p.bytes_scanned),
                            None => (0, 0, 0, std::time::Duration::ZERO, 0.0, 0),
                        };
                        widgets::stat(ui, &util::format_count(files), "Dateien geprüft");
                        widgets::stat(ui, &threats.to_string(), "Funde");
                        widgets::stat(ui, &util::format_duration(secs), "Dauer");
                        widgets::stat(ui, &format!("{}/s", util::format_count(rate as u64)), "Tempo");
                        widgets::stat(ui, &util::format_bytes(bytes), "Daten");
                        if errors > 0 {
                            widgets::stat(ui, &errors.to_string(), "Nicht lesbar");
                        }
                    });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let (label, icon) = if paused { ("Fortsetzen", theme::icons::PLAY) } else { ("Pause", theme::icons::PAUSE) };
                        if widgets::button(ui, label, Some(icon), Kind::Secondary).clicked() {
                            pause_toggle = true;
                        }
                        if widgets::button(ui, "Abbrechen", Some(theme::icons::STOP), Kind::Danger).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        });
        if let Some(run) = &self.running {
            if pause_toggle {
                run.handle.set_paused(!paused);
            }
            if cancel {
                run.handle.cancel();
            }
        }

        if !live.is_empty() {
            ui.add_space(16.0);
            widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
                widgets::card_title(ui, &format!("Bisher gefunden ({})", live.len()));
                ui.add_space(6.0);
                for d in live.iter().rev().take(8) {
                    ui.horizontal(|ui| {
                        let (icon, color) = verdict_look(d.verdict);
                        widgets::icon_badge(ui, 34.0, icon, color);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(egui::RichText::new(&d.name).font(theme::semibold(14.0)).color(theme::TEXT));
                            ui.label(
                                egui::RichText::new(util::shorten_middle(&d.display_path(), 90)).font(theme::mono(12.0)).color(theme::TEXT_TERTIARY),
                            );
                        });
                    });
                }
            });
        }
    }

    // ---------------------------------------------------------------- Ergebnisse

    fn scan_results(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let Some(summary) = self.last_summary.clone() else { return };
        let pending = self.pending_threats();
        let mut quarantine_all = false;
        let mut rescan = false;
        let mut actions: Vec<(usize, RowAction)> = Vec::new();

        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            ui.horizontal(|ui| {
                let (icon, color, title) = if summary.threats == 0 {
                    (theme::icons::SHIELD_CHECK, theme::GREEN, "Keine Bedrohungen gefunden".to_string())
                } else if pending == 0 {
                    (theme::icons::SHIELD_CHECK, theme::GREEN, "Alle Funde wurden behandelt".to_string())
                } else {
                    (theme::icons::WARNING, theme::RED, format!("{} Bedrohung(en) gefunden", pending))
                };
                widgets::icon_badge(ui, 52.0, icon, color);
                // Der Text bekommt nur den Platz neben den Buttons und umbricht, statt sie zu überdecken.
                let right_w = if pending > 1 { 360.0 } else { 190.0 };
                let left_w = (ui.available_width() - right_w - 24.0).max(160.0);
                ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(left_w);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(egui::RichText::new(title).font(theme::display(22.0)).color(theme::TEXT)).wrap());
                    let status = if summary.status == ScanStatus::Cancelled { " · abgebrochen" } else { "" };
                    widgets::secondary(
                        ui,
                        format!(
                            "{} · {} Dateien · {} · {}{}",
                            summary.kind.label(),
                            util::format_count(summary.files_scanned),
                            util::format_duration(summary.duration),
                            format_ts(summary.started_at),
                            status
                        ),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pending > 1 && widgets::button(ui, "Alle isolieren", Some(theme::icons::ARCHIVE_BOX), Kind::Primary).clicked() {
                        quarantine_all = true;
                    }
                    if widgets::button(ui, "Erneut scannen", Some(theme::icons::ARROW_CLOCKWISE), Kind::Secondary).clicked() {
                        rescan = true;
                    }
                });
            });

            if summary.errors > 0 {
                ui.add_space(10.0);
                widgets::info_note(
                    ui,
                    theme::icons::INFO,
                    &format!("{} Elemente konnten nicht gelesen werden (z. B. fehlende Berechtigung oder gesperrte Dateien).", summary.errors),
                    theme::CYAN,
                );
            }

            for (i, row) in self.results.iter().enumerate() {
                ui.add_space(12.0);
                widgets::separator(ui);
                ui.add_space(12.0);
                if let Some(a) = result_row(ui, i, row) {
                    actions.push((i, a));
                }
            }
        });

        let now = ctx.input(|i| i.time);
        for (i, a) in actions {
            match a {
                RowAction::Quarantine => self.quarantine_result(i, now),
                RowAction::Ignore => self.results[i].state = RowState::Ignored,
                RowAction::Delete => {
                    self.confirm = Some(crate::app::Confirm {
                        title: "Datei endgültig löschen?".into(),
                        message: format!("„{}“ wird unwiderruflich gelöscht.", file_name(&self.results[i].detection.path)),
                        confirm_label: "Löschen".into(),
                        danger: true,
                        action: ConfirmAction::DeleteResult(i),
                    });
                }
                RowAction::Allow => {
                    self.confirm = Some(crate::app::Confirm {
                        title: "Datei dauerhaft zulassen?".into(),
                        message: "Diese Datei (anhand ihres SHA-256-Hashes) wird künftig nie mehr gemeldet. Tu das nur, wenn du ihr vertraust."
                            .into(),
                        confirm_label: "Zulassen".into(),
                        danger: false,
                        action: ConfirmAction::AllowResult(i),
                    });
                }
            }
        }
        if quarantine_all {
            self.quarantine_all_results(now);
        }
        if rescan {
            let kind = summary.kind;
            self.start_scan(&ctx, kind);
        }
    }

    // ---------------------------------------------------------------- Ausprobieren

    fn try_card(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut run: Option<bool> = None;
        widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
            ui.horizontal(|ui| {
                widgets::icon_badge(ui, 46.0, theme::icons::FLASK, theme::INDIGO);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    widgets::card_title(ui, "Erkennung ausprobieren");
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(
                                "Erzeugt eine harmlose Testdatei und prüft sie – so siehst du, wie Funde angezeigt und behandelt werden.",
                            )
                            .font(theme::regular(13.5))
                            .color(theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if widgets::button(ui, "Sentinel-Testdatei prüfen", Some(theme::icons::FLASK), Kind::Secondary).clicked() {
                    run = Some(false);
                }
                if widgets::button(ui, "EICAR-Testdatei prüfen", None, Kind::Ghost).clicked() {
                    run = Some(true);
                }
            });
            ui.add_space(4.0);
            widgets::secondary(ui, "Hinweis: Die EICAR-Datei wird auch von anderen Virenscannern (z. B. Windows Defender) sofort gemeldet.");
        });
        if let Some(eicar) = run {
            let dir = self.paths.root().join("testfiles");
            let _ = std::fs::create_dir_all(&dir);
            let result = if eicar {
                testfiles::write_eicar(&dir.join("eicar-test.com"))
            } else {
                testfiles::write_sentinel_test(&dir.join("sentinel-test.txt"))
            };
            let now = ctx.input(|i| i.time);
            match result {
                Ok(()) => {
                    // Der Datenordner ist vom Scan ausgenommen – für den Test gezielt zulassen.
                    self.scan_choice = 2;
                    self.custom_paths = vec![dir.clone()];
                    self.engine_scan_testfiles(&ctx, dir);
                }
                Err(e) => self.toast(ToastKind::Error, format!("Testdatei konnte nicht geschrieben werden: {e}"), now),
            }
        }
    }

    /// Der Datenordner steht auf der Ausnahmeliste der Engine; für den Test wird deshalb mit einer eigenen Engine gescannt.
    fn engine_scan_testfiles(&mut self, ctx: &egui::Context, dir: std::path::PathBuf) {
        let mut settings = self.settings.clone();
        settings.exclusions.retain(|e| !e.starts_with(self.paths.root().to_string_lossy().as_ref()));
        let engine = std::sync::Arc::new(sentinel_engine::Engine::new(self.db.clone(), settings));
        let c = ctx.clone();
        let handle = sentinel_engine::scanner::start(
            engine,
            sentinel_engine::ScanRequest { kind: ScanKind::Custom, roots: vec![dir], extra_files: vec![] },
            Some(std::sync::Arc::new(move || c.request_repaint())),
        );
        self.results.clear();
        self.last_summary = None;
        self.running = Some(crate::app::RunningScan {
            handle,
            kind: ScanKind::Custom,
            progress: None,
            detections: Vec::new(),
            started: std::time::Instant::now(),
        });
        self.log(sentinel_engine::journal::JournalKind::Scan, "Testdatei-Prüfung gestartet", "");
    }
}

pub fn verdict_look(v: Verdict) -> (&'static str, Color32) {
    match v {
        Verdict::Malicious => (theme::icons::SKULL, theme::RED),
        Verdict::Suspicious => (theme::icons::WARNING, theme::ORANGE),
        Verdict::Clean => (theme::icons::SHIELD_CHECK, theme::GREEN),
    }
}

fn result_row(ui: &mut Ui, idx: usize, row: &ResultRow) -> Option<RowAction> {
    let mut action = None;
    let d = &row.detection;
    let id = Id::unique(("result_expanded", idx));
    let mut expanded = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
    let pending = row.state == RowState::Pending;

    ui.horizontal_top(|ui| {
        let (icon, color) = verdict_look(d.verdict);
        widgets::icon_badge(ui, 46.0, icon, if pending { color } else { theme::TEXT_TERTIARY });
        let right_w = if pending { 320.0 } else { 130.0 };
        let mid_w = (ui.available_width() - right_w - 16.0).max(200.0);
        ui.allocate_ui_with_layout(vec2(mid_w, 10.0), Layout::top_down(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
                ui.label(egui::RichText::new(&d.name).font(theme::semibold(15.5)).color(theme::TEXT));
                widgets::verdict_chip(ui, d.verdict);
                widgets::chip(ui, d.category.label(), theme::CYAN);
            });
            ui.label(
                egui::RichText::new(util::shorten_middle(&d.display_path(), (mid_w / 7.3) as usize))
                    .font(theme::mono(12.0))
                    .color(theme::TEXT_SECONDARY),
            );
            if let Some(note) = &row.note {
                ui.label(egui::RichText::new(note).font(theme::regular(12.5)).color(theme::RED));
            }
            if expanded {
                ui.add_space(4.0);
                for r in &d.reasons {
                    ui.add(egui::Label::new(egui::RichText::new(format!("•  {r}")).font(theme::regular(13.0)).color(theme::TEXT_SECONDARY)).wrap());
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} · SHA-256 {}…",
                        d.source.label(),
                        util::format_bytes(d.size),
                        &d.sha256[..16.min(d.sha256.len())]
                    ))
                    .font(theme::mono(11.5))
                    .color(theme::TEXT_TERTIARY),
                );
                if pending && widgets::link(ui, "Immer zulassen …").clicked() {
                    action = Some(RowAction::Allow);
                }
            }
            if widgets::link(ui, if expanded { "Details ausblenden" } else { "Details anzeigen" }).clicked() {
                expanded = !expanded;
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if pending {
                if widgets::icon_button(ui, theme::icons::TRASH, Kind::Danger, true).on_hover_text("Endgültig löschen").clicked() {
                    action = Some(RowAction::Delete);
                }
                if widgets::button(ui, "Ignorieren", None, Kind::Secondary).clicked() {
                    action = Some(RowAction::Ignore);
                }
                if widgets::button(ui, "Isolieren", Some(theme::icons::ARCHIVE_BOX), Kind::Primary).clicked() {
                    action = Some(RowAction::Quarantine);
                }
            } else {
                let (text, col) = match row.state {
                    RowState::Quarantined => ("Isoliert", theme::GREEN),
                    RowState::Ignored => ("Ignoriert", theme::TEXT_SECONDARY),
                    RowState::Allowed => ("Zugelassen", theme::CYAN),
                    RowState::Deleted => ("Gelöscht", theme::GREEN),
                    RowState::Failed => ("Fehlgeschlagen", theme::RED),
                    RowState::Pending => ("", theme::TEXT),
                };
                widgets::chip(ui, text, col);
            }
        });
    });
    ui.data_mut(|data| data.insert_temp(id, expanded));
    let _ = Sense::hover();
    action
}
