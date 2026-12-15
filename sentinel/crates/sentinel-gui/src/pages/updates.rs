//! Einstellungs-Karten „Signatur-Updates“ und „Externe Feeds“.

use egui::{Align, Color32, Layout, Ui};
use sentinel_engine::journal::{format_ago, format_ts, now_ts};
use sentinel_engine::update::crypto::pretty_key_id;
use sentinel_engine::update::feeds::{self, FeedConfig};
use sentinel_engine::update::manifest::format_version;
use sentinel_engine::update::refresh::human_bytes;

use crate::app::SentinelApp;
use crate::glass::GlassStyle;
use crate::theme;
use crate::updates::Health;
use crate::util;
use crate::widgets::{self, Kind};

#[derive(Default)]
struct Actions {
    refresh: bool,
    force: bool,
    cancel: bool,
    rollback: bool,
    apply_url: bool,
    reset_url: bool,
    add_key: bool,
    remove_key: Option<String>,
}

fn health_chip(ui: &mut Ui, health: &Health) {
    match health {
        Health::NotConfigured => widgets::chip(ui, "Nicht eingerichtet", theme::INDIGO),
        Health::Busy => widgets::chip(ui, "Wird aktualisiert", theme::BLUE),
        Health::Failed(_) => widgets::chip(ui, "Fehler", theme::RED),
        Health::Stale { .. } => widgets::chip(ui, "Veraltet", theme::ORANGE),
        Health::Current { .. } => widgets::chip(ui, "Aktuell", theme::GREEN),
        Health::Never => widgets::chip(ui, "Noch nicht geprüft", theme::ORANGE),
    };
}

fn small(ui: &mut Ui, text: impl Into<String>, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text.into()).font(theme::regular(13.0)).color(color)).wrap());
}

impl SentinelApp {
    /// Karte „Signatur-Updates“: Stand, Aktionen, Zeitplan, Quelle und vertrauenswürdige Schlüssel.
    pub fn updates_card(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let time = ctx.input(|i| i.time);
        let now = now_ts();
        let health = self.update_health(now);
        let busy = self.updates.job.is_some();
        let can_update = self.can_update();
        let mut act = Actions::default();
        let mut settings_changed = false;

        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            ui.horizontal(|ui| {
                widgets::card_title(ui, "Signatur-Updates");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| health_chip(ui, &health));
            });
            ui.add_space(2.0);

            // --- Stand
            let info = self.db.info();
            match &self.updates.status.installed {
                Some(i) => {
                    widgets::secondary(
                        ui,
                        format!(
                            "Paket {} · Kanal {}{}",
                            format_version(i.version),
                            i.channel,
                            if i.fallback { " · vorheriges Paket (aktives beschädigt)" } else { "" }
                        ),
                    );
                    small(
                        ui,
                        format!("Erstellt {} · signiert von „{}“ ({})", format_ts(i.created), i.key_label, pretty_key_id(&i.key_id)),
                        theme::TEXT_TERTIARY,
                    );
                    if let Some(until) = i.valid_until {
                        small(ui, format!("Gültig bis {}", format_ts(until)), if until < now { theme::ORANGE } else { theme::TEXT_TERTIARY });
                    }
                }
                None => widgets::secondary(ui, format!("Es gelten die eingebauten Regeln (Version {}).", info.version)),
            }
            if let Some(t) = self.updates.status.state.last_success {
                small(ui, format!("Zuletzt geprüft {} ({})", format_ts(t), format_ago(t, now)), theme::TEXT_TERTIARY);
            }
            match &health {
                Health::Failed(e) => small(ui, e.clone(), theme::RED),
                Health::Stale { since } => small(
                    ui,
                    format!(
                        "Seit {} keine erfolgreiche Prüfung – bitte Verbindung und Quelle kontrollieren.",
                        format_ago(*since, now).trim_start_matches("vor ")
                    ),
                    theme::ORANGE,
                ),
                _ => {}
            }
            for w in &self.updates.status.warnings {
                small(ui, format!("!  {w}"), theme::ORANGE);
            }

            // --- Fortschritt
            if let Some(job) = &self.updates.job {
                ui.add_space(10.0);
                widgets::progress_bar(ui, job.progress.fraction(), time);
                ui.add_space(4.0);
                let detail = if job.progress.fraction().is_some() {
                    format!(
                        "{} · {} von {}",
                        util::shorten_middle(&job.progress.file, 36),
                        human_bytes(job.progress.done),
                        human_bytes(job.progress.total)
                    )
                } else {
                    String::new()
                };
                small(
                    ui,
                    if detail.is_empty() { job.progress.phase.clone() } else { format!("{}  {detail}", job.progress.phase) },
                    theme::TEXT_SECONDARY,
                );
            } else if !self.updates.last_lines.is_empty() {
                ui.add_space(6.0);
                for (is_error, line) in &self.updates.last_lines {
                    small(ui, line.clone(), if *is_error { theme::RED } else { theme::TEXT_TERTIARY });
                }
            }

            // --- Aktionen
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if busy {
                    if widgets::button(ui, "Abbrechen", Some(theme::icons::X), Kind::Secondary).clicked() {
                        act.cancel = true;
                    }
                } else if widgets::button_ex(ui, "Jetzt aktualisieren", Some(theme::icons::CLOUD_ARROW_DOWN), Kind::Primary, can_update, None)
                    .clicked()
                {
                    act.refresh = true;
                }
                if widgets::button_ex(
                    ui,
                    "Vorherige Version",
                    Some(theme::icons::ARROW_COUNTER_CLOCKWISE),
                    Kind::Secondary,
                    self.updates.status.has_previous && !busy,
                    None,
                )
                .clicked()
                {
                    act.rollback = true;
                }
                if self.updates.status.installed.is_some()
                    && widgets::button_ex(ui, "Neu installieren", Some(theme::icons::ARROW_CLOCKWISE), Kind::Ghost, !busy, None)
                        .on_hover_text("Lädt das aktuelle Paket vollständig neu (Reparatur).")
                        .clicked()
                {
                    act.refresh = true;
                    act.force = true;
                }
            });
            if !can_update {
                ui.add_space(8.0);
                widgets::info_note(
                    ui,
                    theme::icons::KEY,
                    "Updates sind abgeschaltet, bis ein Schlüssel eingerichtet ist: Ohne den öffentlichen Schlüssel eines Herausgebers lädt Sentinel nichts herunter und nimmt nichts an. Schlüssel unten einfügen.",
                    theme::INDIGO,
                );
            }

            // --- Zeitplan
            ui.add_space(10.0);
            widgets::separator(ui);
            ui.add_space(8.0);
            settings_changed |= widgets::toggle_row(
                ui,
                "Automatisch aktualisieren",
                "Im Hintergrund prüfen – Signaturen und aktive Feeds. Nur mit eingerichtetem Schlüssel bzw. Feed.",
                &mut self.settings.auto_update,
            );
            if self.settings.auto_update {
                widgets::separator(ui);
                let mut hours = self.settings.update_interval_hours.clamp(1, 168);
                if widgets::setting_row(ui, "Prüfintervall", "Nach einem Fehler wird nach spätestens 30 Minuten erneut versucht.", 190.0, |ui| {
                    widgets::stepper(ui, &mut hours, 1, 168, 1, "Std.")
                }) {
                    self.settings.update_interval_hours = hours;
                    settings_changed = true;
                }
            }

            // --- Quelle
            ui.add_space(6.0);
            widgets::separator(ui);
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Update-Quelle").font(theme::semibold(15.0)).color(theme::TEXT));
            small(
                ui,
                "https://… oder ein Ordner (USB-Stick, Netzlaufwerk, lokaler Spiegel). Pakete sind signiert – eine unsichere Quelle kann nichts unterschieben.",
                theme::TEXT_SECONDARY,
            );
            ui.add_space(4.0);
            let w = ui.available_width().clamp(180.0, 640.0);
            let r = widgets::text_input(ui, "update_url", &mut self.updates.url_input, "Adresse der Update-Quelle", w);
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let dirty = self.updates.url_input.trim() != self.settings.update_url;
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::button_ex(ui, "Übernehmen", None, Kind::Secondary, dirty, None).clicked() || (enter && dirty) {
                    act.apply_url = true;
                }
                if widgets::button_ex(
                    ui,
                    "Standard",
                    None,
                    Kind::Ghost,
                    self.settings.update_url != sentinel_engine::config::DEFAULT_UPDATE_URL,
                    None,
                )
                .clicked()
                {
                    act.reset_url = true;
                }
            });
            if let Some(e) = &self.updates.url_error {
                small(ui, e.clone(), theme::RED);
            }

            // --- Schlüssel
            ui.add_space(8.0);
            widgets::separator(ui);
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Vertrauenswürdige Schlüssel").font(theme::semibold(15.0)).color(theme::TEXT));
            small(ui, "Nur Pakete, die mit einem dieser Schlüssel signiert sind, werden installiert.", theme::TEXT_SECONDARY);
            ui.add_space(4.0);
            for k in &self.updates.status.keys {
                ui.horizontal(|ui| {
                    widgets::icon_badge(
                        ui,
                        34.0,
                        if k.builtin { theme::icons::SEAL_CHECK } else { theme::icons::KEY },
                        if k.builtin { theme::GREEN } else { theme::CYAN },
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(egui::RichText::new(util::shorten_middle(&k.label, 40)).font(theme::semibold(14.0)).color(theme::TEXT));
                        ui.label(
                            egui::RichText::new(format!("{}{}", pretty_key_id(&k.id), if k.builtin { " · eingebaut" } else { "" }))
                                .font(theme::mono(12.0))
                                .color(theme::TEXT_TERTIARY),
                        );
                    });
                    if !k.builtin {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, theme::icons::TRASH, Kind::Ghost, true).on_hover_text("Schlüssel entfernen").clicked() {
                                act.remove_key = Some(k.id.clone());
                            }
                        });
                    }
                });
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let w = (ui.available_width() - 330.0).clamp(200.0, 460.0);
                widgets::text_input(ui, "key_input", &mut self.updates.key_input, "Öffentlicher Schlüssel (Base64)", w);
                widgets::text_input(ui, "key_label", &mut self.updates.key_label, "Name (optional)", 150.0);
                if widgets::button_ex(ui, "Hinzufügen", Some(theme::icons::PLUS), Kind::Secondary, !self.updates.key_input.trim().is_empty(), None)
                    .clicked()
                {
                    act.add_key = true;
                }
            });
            if let Some(e) = &self.updates.key_error {
                small(ui, e.clone(), theme::RED);
            }
        });

        let toast_now = ctx.input(|i| i.time);
        if settings_changed {
            self.save_update_settings();
        }
        if act.apply_url {
            self.apply_update_url(toast_now);
        }
        if act.reset_url {
            self.updates.url_input = sentinel_engine::config::DEFAULT_UPDATE_URL.to_string();
            self.apply_update_url(toast_now);
        }
        if act.add_key {
            self.add_update_key(toast_now);
        }
        if let Some(id) = act.remove_key {
            self.remove_update_key(&id, toast_now);
        }
        if act.rollback {
            self.rollback_update(toast_now);
        }
        if act.cancel {
            self.cancel_refresh();
        }
        if act.refresh {
            self.updates.last_lines.clear();
            self.start_refresh(&ctx, true, act.force);
        }
    }

    /// Karte „Externe Feeds“.
    pub fn feeds_card(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = now_ts();
        let mut remove: Option<usize> = None;
        let mut edit_key: Option<String> = None;
        let mut save_key: Option<String> = None;
        let mut clear_key: Option<String> = None;
        let mut cancel_key = false;
        let mut add: Option<FeedConfig> = None;
        let mut changed = false;
        let has_preset = self.settings.feeds.iter().any(|f| f.id == "malwarebazaar");

        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            ui.horizontal(|ui| {
                widgets::card_title(ui, "Externe Feeds");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::chip(ui, "nicht signiert", theme::ORANGE);
                });
            });
            small(
                ui,
                "Öffentliche Listen bekannter Schadsoftware (SHA-256). Sie sind nicht signiert – die Echtheit stützt sich nur auf HTTPS. Treffer heißen „Feed.<Name>“; Fehlalarme lassen sich als Ausnahme freigeben.",
                theme::TEXT_SECONDARY,
            );
            ui.add_space(8.0);

            if self.settings.feeds.is_empty() {
                small(ui, "Noch kein Feed eingetragen.", theme::TEXT_TERTIARY);
            }
            let count = self.settings.feeds.len();
            for i in 0..count {
                let id = self.settings.feeds[i].id.clone();
                let meta = self.updates.feed_meta.get(&id).cloned();
                let (name, url, auth_header) = {
                    let f = &self.settings.feeds[i];
                    (f.name.clone(), f.url.clone(), f.auth_header.clone())
                };
                let status_line = match &meta {
                    Some(m) if m.error.is_some() => (m.error.clone().unwrap_or_default(), theme::RED),
                    Some(m) if m.last_update.is_some() => (
                        format!("{} Hashes · aktualisiert {}", util::format_count(m.hashes as u64), format_ago(m.last_update.unwrap_or(0), now)),
                        theme::TEXT_TERTIARY,
                    ),
                    _ => ("noch nicht geladen".to_string(), theme::TEXT_TERTIARY),
                };
                let has_key = feeds::has_secret(&self.paths, &id);
                let control_w = if auth_header.is_empty() { 110.0 } else { 160.0 };
                ui.horizontal(|ui| {
                    let left_w = (ui.available_width() - control_w - 24.0).max(140.0);
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(egui::RichText::new(util::shorten_middle(&name, 44)).font(theme::semibold(15.0)).color(theme::TEXT));
                        ui.label(egui::RichText::new(util::shorten_middle(&url, 64)).font(theme::mono(11.5)).color(theme::TEXT_TERTIARY));
                        small(ui, status_line.0.clone(), status_line.1);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::icon_button(ui, theme::icons::TRASH, Kind::Ghost, true).on_hover_text("Feed entfernen").clicked() {
                            remove = Some(i);
                        }
                        if !auth_header.is_empty()
                            && widgets::icon_button(ui, theme::icons::KEY, if has_key { Kind::Success } else { Kind::Secondary }, true)
                                .on_hover_text(if has_key { "API-Schlüssel hinterlegt – bearbeiten" } else { "API-Schlüssel hinterlegen" })
                                .clicked()
                        {
                            edit_key = Some(id.clone());
                        }
                        changed |= widgets::toggle(ui, &mut self.settings.feeds[i].enabled).changed();
                    });
                });
                if self.updates.feed_key_for.as_deref() == Some(id.as_str()) {
                    ui.add_space(6.0);
                    small(
                        ui,
                        format!("API-Schlüssel für „{name}“ (wird als Header „{auth_header}“ gesendet und nur für dich lesbar gespeichert):"),
                        theme::TEXT_SECONDARY,
                    );
                    ui.horizontal_wrapped(|ui| {
                        let w = (ui.available_width() - 330.0).clamp(180.0, 420.0);
                        widgets::text_input_ex(ui, "feed_key", &mut self.updates.feed_key_input, "API-Schlüssel", w, true);
                        if widgets::button_ex(ui, "Speichern", None, Kind::Primary, !self.updates.feed_key_input.trim().is_empty(), None).clicked() {
                            save_key = Some(id.clone());
                        }
                        if has_key && widgets::button(ui, "Löschen", None, Kind::Secondary).clicked() {
                            clear_key = Some(id.clone());
                        }
                        if widgets::button(ui, "Abbrechen", None, Kind::Ghost).clicked() {
                            cancel_key = true;
                        }
                    });
                }
                if i + 1 < count {
                    ui.add_space(6.0);
                    widgets::separator(ui);
                    ui.add_space(6.0);
                }
            }

            ui.add_space(12.0);
            widgets::separator(ui);
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Feed hinzufügen").font(theme::semibold(15.0)).color(theme::TEXT));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                widgets::text_input(ui, "feed_name", &mut self.updates.feed_name, "Name", 170.0);
                let w = (ui.available_width() - 350.0).clamp(160.0, 460.0);
                widgets::text_input(ui, "feed_url", &mut self.updates.feed_url, "https://… (Liste mit SHA-256-Hashes)", w);
                if widgets::button_ex(ui, "Hinzufügen", Some(theme::icons::PLUS), Kind::Secondary, !self.updates.feed_url.trim().is_empty(), None)
                    .clicked()
                {
                    let name = if self.updates.feed_name.trim().is_empty() { "Eigener Feed".to_string() } else { self.updates.feed_name.clone() };
                    add = Some(FeedConfig::custom(&name, &self.updates.feed_url));
                }
            });
            if !has_preset {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if widgets::button(ui, "MalwareBazaar (abuse.ch) hinzufügen", Some(theme::icons::CLOUD_ARROW_DOWN), Kind::Ghost).clicked() {
                        add = Some(FeedConfig::malwarebazaar());
                    }
                    small(
                        ui,
                        "Letzte Einreichungen der letzten 48 Stunden. Der Dienst verlangt eventuell einen kostenlosen API-Schlüssel.",
                        theme::TEXT_TERTIARY,
                    );
                });
            }
            if let Some(e) = &self.updates.feed_error {
                small(ui, e.clone(), theme::RED);
            }
        });

        let toast_now = ctx.input(|i| i.time);
        if changed {
            self.save_update_settings();
        }
        if let Some(i) = remove {
            self.remove_feed(i, toast_now);
        }
        if let Some(id) = edit_key {
            self.updates.feed_key_for = Some(id);
            self.updates.feed_key_input.clear();
        }
        if let Some(id) = save_key {
            self.save_feed_key(&id, toast_now);
        }
        if let Some(id) = clear_key {
            feeds::clear_secret(&self.paths, &id);
            self.updates.feed_key_for = None;
            self.updates.feed_key_input.clear();
        }
        if cancel_key {
            self.updates.feed_key_for = None;
            self.updates.feed_key_input.clear();
        }
        if let Some(feed) = add
            && self.add_feed(&ctx, feed, toast_now)
        {
            self.updates.feed_name.clear();
            self.updates.feed_url.clear();
        }
    }
}
