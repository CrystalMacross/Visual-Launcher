use egui::{Align, Layout, Ui, vec2};
use sentinel_engine::journal::{format_ago, now_ts};
use sentinel_engine::targets;
use sentinel_engine::types::Verdict;

use crate::app::{DialogKind, SentinelApp, file_name};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

impl SentinelApp {
    pub fn page_realtime(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        widgets::heading(ui, "Echtzeitschutz");
        widgets::subtitle(ui, "Neue und geänderte Dateien werden sofort geprüft – noch bevor du sie öffnest.");
        ui.add_space(18.0);

        // ---- Hauptschalter
        let mut on = self.realtime.is_some();
        let mut toggled = false;
        widgets::card(ui, GlassStyle::card().with_radius(30.0), 26.0, |ui| {
            ui.horizontal(|ui| {
                widgets::icon_badge(ui, 56.0, theme::icons::LIGHTNING, if on { theme::GREEN } else { theme::ORANGE });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(
                        egui::RichText::new(if on { "Echtzeitschutz ist aktiv" } else { "Echtzeitschutz ist ausgeschaltet" })
                            .font(theme::display(24.0))
                            .color(theme::TEXT),
                    );
                    widgets::secondary(
                        ui,
                        if on {
                            let n = self.watch_dirs().len();
                            if n == 1 { "1 Ordner wird überwacht.".to_string() } else { format!("{n} Ordner werden überwacht.") }
                        } else {
                            "Neue Dateien werden nicht automatisch geprüft.".to_string()
                        },
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::toggle(ui, &mut on).changed() {
                        toggled = true;
                    }
                });
            });
            if let Some(err) = &self.realtime_error {
                ui.add_space(12.0);
                widgets::info_note(
                    ui,
                    theme::icons::WARNING,
                    &format!("Die Überwachung konnte nicht vollständig gestartet werden: {err}"),
                    theme::ORANGE,
                );
            }
        });
        if toggled {
            self.settings.realtime_enabled = on;
            if on {
                self.realtime_error = None;
                self.start_realtime(Some(&ctx));
            } else {
                self.stop_realtime();
            }
            self.settings.save(&self.paths.config_file()).ok();
        }
        ui.add_space(16.0);

        // ---- Einstellungen & Ordner
        let mut open_dialog = false;
        let mut remove: Option<usize> = None;
        let mut reset = false;
        let mut changed = false;
        let dirs = self.watch_dirs();
        let is_default = self.settings.watch_dirs.is_empty();
        widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
            changed |= widgets::toggle_row(
                ui,
                "Funde automatisch isolieren",
                "Eindeutig schädliche Dateien kommen sofort in die Quarantäne; Verdächtiges wird nur gemeldet",
                &mut self.settings.auto_quarantine,
            );
            ui.add_space(8.0);
            widgets::separator(ui);
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                widgets::card_title(ui, "Überwachte Ordner");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, "Ordner hinzufügen", Some(theme::icons::PLUS), Kind::Secondary).clicked() {
                        open_dialog = true;
                    }
                    if !is_default && widgets::button(ui, "Standard", Some(theme::icons::ARROW_COUNTER_CLOCKWISE), Kind::Ghost).clicked() {
                        reset = true;
                    }
                });
            });
            ui.add_space(4.0);
            for (i, d) in dirs.iter().enumerate() {
                ui.horizontal(|ui| {
                    widgets::icon_badge(ui, 34.0, theme::icons::FOLDER_SIMPLE, theme::BLUE);
                    ui.label(
                        egui::RichText::new(util::shorten_middle(&d.display().to_string(), 74)).font(theme::mono(12.5)).color(theme::TEXT_SECONDARY),
                    );
                    if !is_default {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, theme::icons::X, Kind::Ghost, true).clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                });
            }
        });
        if open_dialog {
            self.open_dialog(&ctx, DialogKind::WatchFolder);
        }
        if reset {
            self.settings.watch_dirs.clear();
            changed = true;
        }
        if let Some(i) = remove {
            let mut v = self.watch_dirs();
            v.remove(i);
            self.settings.watch_dirs = v;
            changed = true;
        }
        if changed {
            self.save_settings();
        }
        ui.add_space(16.0);

        // ---- Live-Feed
        widgets::card(ui, GlassStyle::card(), 24.0, |ui| {
            widgets::card_title(ui, "Live-Aktivität");
            ui.add_space(4.0);
            if self.feed.is_empty() {
                widgets::empty_state(
                    ui,
                    theme::icons::PULSE,
                    "Noch keine Aktivität",
                    "Neue oder geänderte Dateien in den überwachten Ordnern erscheinen hier.",
                );
            }
            let now = now_ts();
            for (i, item) in self.feed.iter().take(14).enumerate() {
                if i > 0 {
                    ui.add_space(2.0);
                }
                ui.horizontal(|ui| {
                    let (icon, color) = match item.verdict {
                        Verdict::Clean => (theme::icons::SHIELD_CHECK, theme::GREEN),
                        Verdict::Suspicious => (theme::icons::WARNING, theme::ORANGE),
                        Verdict::Malicious => (theme::icons::SKULL, theme::RED),
                    };
                    widgets::icon_badge(ui, 34.0, icon, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let title = match &item.name {
                            Some(n) => format!("{n} – {}", if item.quarantined { "blockiert und isoliert" } else { "gefunden" }),
                            None => format!("{} geprüft – sauber", file_name(&item.path)),
                        };
                        ui.label(egui::RichText::new(title).font(theme::semibold(14.0)).color(theme::TEXT));
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {}",
                                format_ago(item.ts, now),
                                util::shorten_middle(&item.path.display().to_string(), 70)
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::TEXT_TERTIARY),
                        );
                    });
                });
            }
        });
        ui.add_space(16.0);
        widgets::info_note(
            ui,
            theme::icons::INFO,
            "Prototyp-Hinweis: Die Überwachung läuft im Benutzermodus über Dateisystem-Ereignisse. Anders als ein Kernel-Treiber kann sie den Start einer Datei nicht blockieren, sondern meldet Funde kurz nach dem Schreiben.",
            theme::CYAN,
        );
        let _ = (vec2(0.0, 0.0), targets::default_watch_dirs);
    }
}
