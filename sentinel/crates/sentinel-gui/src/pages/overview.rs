use egui::{Align, Align2, Color32, Id, Layout, Sense, Ui, pos2, vec2};
use sentinel_engine::journal::{JournalKind, format_ago, now_ts};
use sentinel_engine::types::ScanKind;

use crate::app::{Page, SentinelApp};
use crate::glass::GlassStyle;
use crate::theme;
use crate::updates::Health;
use crate::util;
use crate::widgets::{self, Kind, ShieldGlyph};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Protected,
    Partial,
    Alert,
    Scanning,
}

pub fn journal_icon(kind: JournalKind) -> (&'static str, Color32) {
    match kind {
        JournalKind::Info => (theme::icons::INFO, theme::CYAN),
        JournalKind::Scan => (theme::icons::MAGNIFYING_GLASS, theme::BLUE),
        JournalKind::Threat => (theme::icons::BUG, theme::RED),
        JournalKind::Quarantine => (theme::icons::ARCHIVE_BOX, theme::ORANGE),
        JournalKind::Restore => (theme::icons::ARROW_COUNTER_CLOCKWISE, theme::GREEN),
        JournalKind::Delete => (theme::icons::TRASH, theme::RED),
        JournalKind::Realtime => (theme::icons::LIGHTNING, theme::GREEN),
        JournalKind::Settings => (theme::icons::SLIDERS_HORIZONTAL, theme::INDIGO),
        JournalKind::Update => (theme::icons::CLOUD_ARROW_DOWN, theme::CYAN),
    }
}

/// Kurzer Satz zum Stand der Signatur-Updates (und ob er Aufmerksamkeit braucht).
fn update_summary(health: &Health) -> (String, bool) {
    let now = now_ts();
    match health {
        Health::NotConfigured => ("Nicht eingerichtet – es gelten die eingebauten Regeln.".to_string(), false),
        Health::Busy => ("Wird gerade aktualisiert …".to_string(), false),
        Health::Failed(e) => (format!("Letztes Update fehlgeschlagen: {}", util::shorten_middle(e, 80)), true),
        Health::Stale { since } => (format!("Seit {} nicht aktualisiert – bitte prüfen.", format_ago(*since, now).trim_start_matches("vor ")), true),
        Health::Current { at } => (format!("Aktuell – zuletzt geprüft {}.", format_ago(*at, now)), false),
        Health::Never => ("Noch nicht geprüft.".to_string(), false),
    }
}

impl SentinelApp {
    fn status(&self) -> Status {
        if self.pending_threats() > 0 {
            Status::Alert
        } else if self.running.is_some() {
            Status::Scanning
        } else if self.realtime.is_none() {
            Status::Partial
        } else {
            Status::Protected
        }
    }

    pub fn page_overview(&mut self, ui: &mut Ui) {
        widgets::heading(ui, "Übersicht");
        let sub = match self.stats.last_scan_ts {
            Some(ts) => format!("Letzter Scan {} · {} Scans insgesamt", format_ago(ts, now_ts()), self.stats.total_scans),
            None => "Noch kein Scan durchgeführt – starte einen Schnellscan, um dein Gerät zu prüfen.".to_string(),
        };
        widgets::subtitle(ui, &sub);
        ui.add_space(18.0);

        self.hero(ui);
        ui.add_space(16.0);
        self.stat_tiles(ui);
        ui.add_space(16.0);

        let gap = 16.0;
        let col_w = (ui.available_width() - gap) / 2.0;
        if col_w >= 330.0 {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(vec2(col_w, 10.0), Layout::top_down(Align::Min), |ui| self.layers_card(ui));
                ui.allocate_ui_with_layout(vec2(col_w, 10.0), Layout::top_down(Align::Min), |ui| self.activity_card(ui));
            });
        } else {
            self.layers_card(ui);
            ui.add_space(gap);
            self.activity_card(ui);
        }
    }

    fn hero(&mut self, ui: &mut Ui) {
        let status = self.status();
        let (title, text, color, color2, glyph) = match status {
            Status::Protected => (
                "Dein Gerät ist geschützt".to_string(),
                "Echtzeitschutz und alle Schutzebenen sind aktiv.".to_string(),
                theme::GREEN,
                theme::CYAN,
                ShieldGlyph::Check,
            ),
            Status::Partial => (
                "Teilweise geschützt".to_string(),
                "Der Echtzeitschutz ist ausgeschaltet – neue Dateien werden nicht automatisch geprüft.".to_string(),
                theme::ORANGE,
                Color32::from_rgb(255, 214, 10),
                ShieldGlyph::Alert,
            ),
            Status::Alert => (
                "Aktion erforderlich".to_string(),
                format!("{} Bedrohung(en) warten auf deine Entscheidung.", self.pending_threats()),
                theme::RED,
                theme::ORANGE,
                ShieldGlyph::Alert,
            ),
            Status::Scanning => {
                let p = self.running.as_ref().and_then(|r| r.progress.as_ref());
                let line = match p {
                    Some(p) => format!("{} Dateien geprüft · {} Funde", util::format_count(p.files_done), p.threats),
                    None => "Dateien werden gesammelt…".to_string(),
                };
                ("Scan läuft…".to_string(), line, theme::BLUE, theme::CYAN, ShieldGlyph::Pulse)
            }
        };

        let now = ui.ctx().input(|i| i.time);
        let layers_on = self.protection_layers().iter().filter(|(on, _)| *on).count();
        let fraction = match status {
            Status::Scanning => self.running.as_ref().and_then(|r| r.progress.as_ref()).and_then(|p| p.fraction()),
            Status::Alert => Some(1.0),
            _ => Some(layers_on as f32 / 4.0),
        };
        let fraction = fraction.map(|f| ui.ctx().animate_value_with_time(Id::unique("hero_ring"), f, 0.5));

        let mut action: Option<u8> = None;
        widgets::card(ui, GlassStyle::card().with_radius(34.0), 28.0, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 30.0;
                let (ring_rect, _) = ui.allocate_exact_size(vec2(196.0, 196.0), Sense::hover());
                let c = ring_rect.center();
                widgets::progress_ring(ui.painter(), c, 88.0, 9.0, fraction, color, color2, now);
                let shield = egui::Rect::from_center_size(c + vec2(0.0, 2.0), vec2(92.0, 106.0));
                widgets::shield_badge(ui.painter(), shield, color, glyph);

                ui.vertical(|ui| {
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new(&title).font(theme::display(31.0)).color(theme::TEXT));
                    ui.add_space(2.0);
                    ui.add(egui::Label::new(egui::RichText::new(&text).font(theme::regular(15.0)).color(theme::TEXT_SECONDARY)).wrap());
                    ui.add_space(18.0);
                    ui.horizontal(|ui| match status {
                        Status::Protected => {
                            if widgets::button(ui, "Schnellscan", Some(theme::icons::LIGHTNING), Kind::Primary).clicked() {
                                action = Some(0);
                            }
                            if widgets::button(ui, "Vollständiger Scan", Some(theme::icons::HARD_DRIVES), Kind::Secondary).clicked() {
                                action = Some(1);
                            }
                        }
                        Status::Partial => {
                            if widgets::button(ui, "Echtzeitschutz einschalten", Some(theme::icons::LIGHTNING), Kind::Primary).clicked() {
                                action = Some(2);
                            }
                            if widgets::button(ui, "Schnellscan", None, Kind::Secondary).clicked() {
                                action = Some(0);
                            }
                        }
                        Status::Alert => {
                            if widgets::button(ui, "Ergebnisse ansehen", Some(theme::icons::LIST_MAGNIFYING_GLASS), Kind::Danger).clicked() {
                                action = Some(3);
                            }
                            if widgets::button(ui, "Alle isolieren", Some(theme::icons::ARCHIVE_BOX), Kind::Secondary).clicked() {
                                action = Some(4);
                            }
                        }
                        Status::Scanning => {
                            if widgets::button(ui, "Zum Scan", Some(theme::icons::ARROW_RIGHT), Kind::Primary).clicked() {
                                action = Some(3);
                            }
                        }
                    });
                });
            });
        });
        let ctx = ui.ctx().clone();
        match action {
            Some(0) => self.start_scan(&ctx, ScanKind::Quick),
            Some(1) => self.start_scan(&ctx, ScanKind::Full),
            Some(2) => {
                self.settings.realtime_enabled = true;
                self.realtime_error = None;
                self.save_settings();
                self.start_realtime(Some(&ctx));
            }
            Some(3) => self.page = Page::Scan,
            Some(4) => {
                let now = ctx.input(|i| i.time);
                self.quarantine_all_results(now);
            }
            _ => {}
        }
    }

    fn stat_tiles(&mut self, ui: &mut Ui) {
        let sig = self.db.info();
        let tiles: [(&str, &str, f32, Color32); 4] = [
            ("Dateien geprüft", theme::icons::FILES, self.stats.total_files_scanned as f32, theme::BLUE),
            ("Bedrohungen gefunden", theme::icons::BUG, self.stats.total_threats as f32, theme::RED),
            ("In Quarantäne", theme::icons::ARCHIVE_BOX, self.q_items.len() as f32, theme::ORANGE),
            ("Regeln & Hashes", theme::icons::FINGERPRINT, (sig.rule_count + sig.hash_count) as f32, theme::GREEN),
        ];
        let gap = 14.0;
        let w = ui.available_width();
        let per_row = if w >= 760.0 { 4 } else { 2 };
        let tile_w = (w - gap * (per_row as f32 - 1.0)) / per_row as f32;
        let ctx = ui.ctx().clone();
        for row in tiles.chunks(per_row) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (label, icon, value, color) in row {
                    widgets::card_fixed(ui, vec2(tile_w, 134.0), GlassStyle::card().with_radius(24.0), 18.0, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.horizontal(|ui| {
                            widgets::icon_badge(ui, 36.0, icon, *color);
                        });
                        ui.add_space(9.0);
                        let shown = ctx.animate_value_with_time(Id::unique(("count", *label)), *value, 0.7);
                        ui.label(egui::RichText::new(util::format_count(shown.round() as u64)).font(theme::display(30.0)).color(theme::TEXT));
                        ui.label(egui::RichText::new(*label).font(theme::regular(13.0)).color(theme::TEXT_SECONDARY));
                    });
                }
            });
            ui.add_space(gap - 4.0);
        }
    }

    fn layers_card(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
            widgets::card_title(ui, "Schutzebenen");
            ui.add_space(6.0);
            let mut realtime = self.settings.realtime_enabled && self.realtime.is_some();
            if widgets::toggle_row(ui, "Echtzeitschutz", "Prüft neue und geänderte Dateien sofort", &mut realtime) {
                self.settings.realtime_enabled = realtime;
                if realtime {
                    self.realtime_error = None;
                    self.start_realtime(Some(&ctx));
                } else {
                    self.stop_realtime();
                }
                self.settings.save(&self.paths.config_file()).ok();
            }
            widgets::separator(ui);
            let mut changed = false;
            changed |= widgets::toggle_row(ui, "Heuristik", "Erkennt unbekannte Schadsoftware am Verhalten", &mut self.settings.heuristics);
            widgets::separator(ui);
            changed |= widgets::toggle_row(ui, "Archive prüfen", "ZIP-Dateien und Office-Dokumente entpacken", &mut self.settings.scan_archives);
            widgets::separator(ui);
            changed |= widgets::toggle_row(ui, "Unerwünschte Programme", "Hacking-Werkzeuge und PUPs melden", &mut self.settings.detect_pup);
            if changed {
                self.save_settings();
            }
            widgets::separator(ui);
            let health = self.update_health(now_ts());
            let (text, _) = update_summary(&health);
            if widgets::toggle_row(ui, "Automatische Updates", &text, &mut self.settings.auto_update) {
                self.save_update_settings();
            }
        });
    }

    fn activity_card(&mut self, ui: &mut Ui) {
        let mut go_journal = false;
        widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
            ui.horizontal(|ui| {
                widgets::card_title(ui, "Letzte Aktivität");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button_ex(ui, "Alle", None, Kind::Ghost, true, None).clicked() {
                        go_journal = true;
                    }
                });
            });
            ui.add_space(4.0);
            if self.journal_entries.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| widgets::secondary(ui, "Noch keine Aktivität."));
                ui.add_space(30.0);
            }
            let now = now_ts();
            for (i, e) in self.journal_entries.iter().take(6).enumerate() {
                if i > 0 {
                    ui.add_space(2.0);
                }
                let (icon, color) = journal_icon(e.kind);
                ui.horizontal(|ui| {
                    widgets::icon_badge(ui, 34.0, icon, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(egui::RichText::new(util::shorten_middle(&e.title, 34)).font(theme::semibold(14.0)).color(theme::TEXT));
                        let detail = if e.detail.is_empty() {
                            format_ago(e.ts, now)
                        } else {
                            format!("{} · {}", format_ago(e.ts, now), util::shorten_middle(&e.detail, 34))
                        };
                        ui.label(egui::RichText::new(detail).font(theme::regular(12.5)).color(theme::TEXT_TERTIARY));
                    });
                });
            }
        });
        if go_journal {
            self.page = Page::Journal;
        }
        let _ = Align2::CENTER_CENTER;
        let _ = pos2(0.0, 0.0);
    }
}
