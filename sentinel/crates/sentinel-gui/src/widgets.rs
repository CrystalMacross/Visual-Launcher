//! Glas-Widgets: Karten, Buttons, Schalter, Segmente, Chips, Ringe.

use egui::{Align, Align2, Color32, CursorIcon, FontId, Layout, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::glass::{self, GlassStyle, Outline, Rgba};
use crate::theme;

// ---------------------------------------------------------------------------------------------
// Karten
// ---------------------------------------------------------------------------------------------

/// Glaskarte über die volle verfügbare Breite; die Höhe folgt dem Inhalt.
pub fn card<R>(ui: &mut Ui, style: GlassStyle, padding: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let painter = ui.painter().clone();
    let slot = painter.add(Shape::Noop);
    let avail = ui.available_rect_before_wrap();
    let mut child = ui.new_child(UiBuilder::new().max_rect(avail.shrink(padding)).layout(Layout::top_down(Align::Min)));
    child.set_width(avail.width() - 2.0 * padding);
    let result = add(&mut child);
    let used = child.min_rect();
    let outer = Rect::from_min_max(avail.min, pos2(avail.max.x, used.max.y + padding));
    ui.allocate_rect(outer, Sense::hover());
    painter.set(slot, Shape::Vec(glass::glass_shapes(outer, &style)));
    result
}

/// Glaskarte mit fester Größe (für Raster aus gleich großen Kacheln).
pub fn card_fixed<R>(ui: &mut Ui, size: Vec2, style: GlassStyle, padding: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().extend(glass::glass_shapes(rect, &style));
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect.shrink(padding)).layout(Layout::top_down(Align::Min)));
    add(&mut child)
}

// ---------------------------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Success,
    Danger,
    Ghost,
}

fn button_style(kind: Kind, hover: f32, enabled: bool) -> (GlassStyle, Color32) {
    let dim = if enabled { 1.0 } else { 0.45 };
    let with_alpha = |c: Color32, a: f32| {
        let [r, g, b, _] = c.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, (a * 255.0 * dim) as u8)
    };
    match kind {
        Kind::Primary => (GlassStyle::tinted(with_alpha(theme::BLUE, 0.72 + 0.14 * hover)), Color32::WHITE),
        Kind::Success => (GlassStyle::tinted(with_alpha(theme::GREEN, 0.66 + 0.14 * hover)), Color32::WHITE),
        Kind::Danger => (GlassStyle::tinted(with_alpha(theme::RED, 0.62 + 0.14 * hover)), Color32::WHITE),
        Kind::Secondary => {
            let mut s = GlassStyle::control().brighter(0.05 * hover);
            s.fill *= dim;
            s.rim *= dim.max(0.6);
            (s, theme::white((244.0 * dim) as u8))
        }
        Kind::Ghost => {
            let mut s = GlassStyle::flat();
            s.fill = 0.0 + 0.10 * hover;
            s.sheen = 0.0;
            s.rim = 0.9 * hover;
            s.glow = 0.0;
            (s, theme::white((200.0 + 44.0 * hover) as u8))
        }
    }
}

pub fn button(ui: &mut Ui, label: &str, icon: Option<&str>, kind: Kind) -> Response {
    button_ex(ui, label, icon, kind, true, None)
}

pub fn button_ex(ui: &mut Ui, label: &str, icon: Option<&str>, kind: Kind, enabled: bool, min_width: Option<f32>) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::semibold(14.5), Color32::PLACEHOLDER);
    let icon_size = 17.0;
    let gap = 8.0;
    let pad_x = 20.0;
    let icon_w = if icon.is_some() && !label.is_empty() {
        icon_size + gap
    } else if icon.is_some() {
        icon_size
    } else {
        0.0
    };
    let w = (pad_x * 2.0 + icon_w + galley.size().x).max(min_width.unwrap_or(0.0));
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), if enabled { Sense::click() } else { Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered() && enabled, 0.12);
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), resp.is_pointer_button_down_on() && enabled, 0.08);
    let vis = rect.shrink(press * 1.6);
    let (style, text_color) = button_style(kind, hover, enabled);
    let style = style.with_radius(vis.height() / 2.0);
    let painter = ui.painter();
    painter.extend(glass::glass_shapes(vis, &style));

    let total = icon_w + galley.size().x;
    let mut x = vis.center().x - total / 2.0;
    if let Some(ic) = icon {
        painter.text(pos2(x + icon_size / 2.0, vis.center().y), Align2::CENTER_CENTER, ic, theme::icon_font(icon_size), text_color);
        x += icon_w;
    }
    if !label.is_empty() {
        painter.galley(pos2(x, vis.center().y - galley.size().y / 2.0), galley, text_color);
    }
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Runder Symbol-Button.
pub fn icon_button(ui: &mut Ui, icon: &str, kind: Kind, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), if enabled { Sense::click() } else { Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered() && enabled, 0.12);
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), resp.is_pointer_button_down_on() && enabled, 0.08);
    let vis = rect.shrink(press * 1.5);
    let (style, color) = button_style(kind, hover, enabled);
    let painter = ui.painter();
    painter.extend(glass::glass_shapes(vis, &style.with_radius(18.0)));
    painter.text(vis.center(), Align2::CENTER_CENTER, icon, theme::icon_font(17.0), color);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

// ---------------------------------------------------------------------------------------------
// Schalter, Segmente, Eingabe
// ---------------------------------------------------------------------------------------------

/// iOS-artiger Schalter mit gläsernem, beim Drücken wachsendem Daumen.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(56.0, 34.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id.with("on"), *on, 0.22);
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), resp.is_pointer_button_down_on(), 0.10);
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);

    let tint = {
        let [r, g, b, _] = theme::GREEN.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, (t * 0.88 * 255.0) as u8)
    };
    let mut track = GlassStyle { tint: if t > 0.01 { Some(tint) } else { None }, ..GlassStyle::control() };
    track.radius = 17.0;
    track.fill = 0.16 + 0.03 * hover;
    track.shadow = 0.0;
    ui.painter().extend(glass::glass_shapes(rect, &track));

    let thumb_h = 28.0 + press * 1.0;
    let thumb_w = 36.0 + press * 8.0;
    let travel = rect.width() - 6.0 - thumb_w;
    let x = rect.min.x + 3.0 + t * travel;
    let thumb = Rect::from_min_size(pos2(x, rect.center().y - thumb_h / 2.0), vec2(thumb_w, thumb_h));
    let thumb_style = GlassStyle { radius: thumb_h / 2.0, fill: 0.95, sheen: 0.10, tint: None, rim: 0.9, shadow: 0.55, glow: 0.0 };
    ui.painter().extend(glass::glass_shapes(thumb, &thumb_style));
    ui.ctx().set_cursor_icon(if resp.hovered() { CursorIcon::PointingHand } else { CursorIcon::Default });
    resp
}

/// Segment-Auswahl; die Markierung gleitet animiert zum gewählten Eintrag.
pub fn segmented(ui: &mut Ui, selected: &mut usize, labels: &[&str]) -> Response {
    let font = theme::semibold(14.0);
    let widths: Vec<f32> =
        labels.iter().map(|l| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 40.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 8.0;
    let (rect, mut resp) = ui.allocate_exact_size(vec2(total, 44.0), Sense::hover());
    let id = resp.id;

    ui.painter()
        .extend(glass::glass_shapes(rect, &GlassStyle { radius: 22.0, fill: 0.07, sheen: 0.04, shadow: 0.0, glow: 0.6, ..GlassStyle::flat() }));

    let mut x = rect.min.x + 4.0;
    let mut seg_rects = Vec::new();
    for w in &widths {
        seg_rects.push(Rect::from_min_size(pos2(x, rect.min.y + 4.0), vec2(*w, 36.0)));
        x += w;
    }
    let mut changed = false;
    for (i, r) in seg_rects.iter().enumerate() {
        let r_resp = ui.interact(*r, id.with(i), Sense::click());
        if r_resp.clicked() && *selected != i {
            *selected = i;
            changed = true;
        }
        if r_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }
    let target = seg_rects[(*selected).min(seg_rects.len() - 1)];
    let px = ui.ctx().animate_value_with_time(id.with("x"), target.min.x, 0.22);
    let pw = ui.ctx().animate_value_with_time(id.with("w"), target.width(), 0.22);
    let pill = Rect::from_min_size(pos2(px, target.min.y), vec2(pw, target.height()));
    ui.painter().extend(glass::glass_shapes(pill, &GlassStyle::control().brighter(0.06).with_radius(18.0)));

    for (i, r) in seg_rects.iter().enumerate() {
        let active = i == *selected;
        let a = ui.ctx().animate_bool_with_time(id.with(("t", i)), active, 0.2);
        let color = Color32::from_white_alpha((150.0 + 100.0 * a) as u8);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, labels[i], font.clone(), color);
    }
    if changed {
        resp.mark_changed();
    }
    resp
}

/// Einzeiliges Eingabefeld im Glas-Stil.
pub fn text_input(ui: &mut Ui, id_salt: &'static str, text: &mut String, hint: &str, width: f32) -> Response {
    text_input_ex(ui, id_salt, text, hint, width, false)
}

/// Wie [`text_input`]; mit `password` werden die Zeichen verdeckt (API-Schlüssel).
pub fn text_input_ex(ui: &mut Ui, id_salt: &'static str, text: &mut String, hint: &str, width: f32, password: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let id = ui.scope_id().with(("input", id_salt));
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let f = ui.ctx().animate_bool_with_time(id.with("f"), focused, 0.15);
    let style = GlassStyle { radius: 20.0, fill: 0.07 + 0.04 * f, sheen: 0.03, shadow: 0.0, glow: 0.5, rim: 0.8 + 0.6 * f, ..GlassStyle::flat() };
    ui.painter().extend(glass::glass_shapes(rect, &style));
    let inner = Rect::from_min_max(rect.min + vec2(16.0, 4.0), rect.max - vec2(14.0, 4.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
    child.add_sized(
        inner.size(),
        egui::TextEdit::singleline(text)
            .id(id)
            .password(password)
            .hint_text(egui::RichText::new(hint).color(theme::TEXT_TERTIARY))
            .frame(egui::Frame::NONE)
            .font(theme::regular(14.5))
            .margin(egui::Margin::ZERO),
    )
}

/// Fortschrittsbalken im Glas-Stil. `fraction = None` zeigt einen wandernden Abschnitt (unbestimmt).
pub fn progress_bar(ui: &mut Ui, fraction: Option<f32>, time: f64) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
    ui.painter().extend(glass::glass_shapes(
        rect,
        &GlassStyle { radius: 5.0, fill: 0.05, sheen: 0.0, shadow: 0.0, glow: 0.0, rim: 0.7, ..GlassStyle::flat() },
    ));
    let (from, to) = match fraction {
        Some(f) => (0.0, f.clamp(0.0, 1.0)),
        None => {
            let phase = ((time * 0.8) % 1.0) as f32;
            let head = phase * 1.3;
            ((head - 0.3).max(0.0), head.min(1.0))
        }
    };
    if to - from > 0.002 {
        let w = rect.width();
        let bar = Rect::from_min_max(pos2(rect.min.x + w * from, rect.min.y), pos2(rect.min.x + w * to, rect.max.y)).shrink2(vec2(0.0, 0.5));
        let radius = bar.height() / 2.0;
        ui.painter().rect_filled(bar, radius, theme::BLUE);
        ui.painter().rect_filled(Rect::from_min_max(bar.min, pos2(bar.max.x, bar.center().y)), radius, Color32::from_white_alpha(38));
    }
    resp
}

// ---------------------------------------------------------------------------------------------
// Chips, Beschriftungen
// ---------------------------------------------------------------------------------------------

/// Kleine getönte Kapsel („Schädlich“, „Trojaner“ …). Gibt die Breite zurück.
pub fn chip(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let font = theme::semibold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let size = vec2(galley.size().x + 20.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let style = GlassStyle {
        radius: 12.0,
        fill: 0.05,
        sheen: 0.04,
        tint: Some(Color32::from_rgba_unmultiplied(r, g, b, 70)),
        rim: 0.9,
        shadow: 0.0,
        glow: 0.0,
    };
    ui.painter().extend(glass::glass_shapes(rect, &style));
    let text_color = Rgba::from_color(color).mix(Rgba::white(1.0), 0.45).to_color();
    ui.painter().galley(pos2(rect.min.x + 10.0, rect.center().y - galley.size().y / 2.0), galley, text_color);
    resp
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::display(34.0)).color(theme::TEXT));
}

pub fn subtitle(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::regular(15.0)).color(theme::TEXT_SECONDARY));
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::semibold(12.5)).color(theme::TEXT_TERTIARY));
}

pub fn card_title(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::semibold(17.0)).color(theme::TEXT));
}

pub fn secondary(ui: &mut Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text.into()).font(theme::regular(13.5)).color(theme::TEXT_SECONDARY));
}

pub fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Color32::from_white_alpha(22));
}

/// Zeile „Titel / Beschreibung … Schalter“.
pub fn toggle_row(ui: &mut Ui, title: &str, description: &str, value: &mut bool) -> bool {
    setting_row(ui, title, description, 56.0, |ui| toggle(ui, value).changed())
}

// ---------------------------------------------------------------------------------------------
// Ringe, Schild
// ---------------------------------------------------------------------------------------------

/// Fortschrittsring. `fraction = None` zeichnet einen kreisenden Bogen (unbestimmter Fortschritt).
#[allow(clippy::too_many_arguments)]
pub fn progress_ring(painter: &egui::Painter, center: Pos2, radius: f32, width: f32, fraction: Option<f32>, a: Color32, b: Color32, time: f64) {
    let track = Rgba::white(0.11);
    painter.extend(glass::arc_band(center, radius, width, 0.0, std::f32::consts::TAU - 0.0005, &move |_| track));
    let (ca, cb) = (Rgba::from_color(a), Rgba::from_color(b));
    let start = -std::f32::consts::FRAC_PI_2;
    match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0);
            let sweep = f * std::f32::consts::TAU;
            if f > 0.985 {
                // voller Ring: Farbverlauf spiegeln, damit am Start-/Endpunkt keine Naht sichtbar ist
                painter.extend(glass::arc_band(center, radius, width, start, std::f32::consts::TAU - 0.002, &move |t| {
                    let tri = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
                    ca.mix(cb, tri)
                }));
            } else if sweep > 0.02 {
                painter.extend(glass::arc_band(center, radius, width, start, sweep, &move |t| ca.mix(cb, t)));
            }
        }
        None => {
            let rot = (time as f32 * 2.4) % std::f32::consts::TAU;
            painter.extend(glass::arc_band(center, radius, width, start + rot, std::f32::consts::TAU * 0.3, &move |t| ca.mix(cb, t)));
        }
    }
}

/// Glas-Schild mit Häkchen/Ausrufezeichen. `kind`: 0 = Häkchen, 1 = Ausrufezeichen.
pub fn shield_badge(painter: &egui::Painter, rect: Rect, color: Color32, glyph: ShieldGlyph) {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    painter.add(glass::glow_disc(rect.center(), rect.width() * 0.95, color, 0.30));
    let outline = Outline::shield(rect);
    let style = GlassStyle {
        radius: 0.0,
        fill: 0.10,
        sheen: 0.20,
        tint: Some(Color32::from_rgba_unmultiplied(r, g, b, 190)),
        rim: 1.5,
        shadow: 0.0,
        glow: 1.5,
    };
    // weicher Schlagschatten des Schilds
    let shadow_outline = Outline::shield(rect.translate(vec2(0.0, rect.height() * 0.06)).expand(rect.width() * 0.02));
    let shadow_mesh = glass::fan_fill(&shadow_outline, rect.center(), &|_| Rgba::new(0.0, 0.0, 0.0, 0.22), rect.width() * 0.08);
    painter.add(Shape::mesh(shadow_mesh));
    painter.extend(glass::glass_shapes_outline(&outline, rect, &style));

    let c = rect.center();
    let u = rect.width();
    let stroke = Stroke::new(u * 0.075, Color32::WHITE);
    match glyph {
        ShieldGlyph::Check => {
            let pts = vec![pos2(c.x - u * 0.19, c.y + u * 0.01), pos2(c.x - u * 0.05, c.y + u * 0.15), pos2(c.x + u * 0.21, c.y - u * 0.13)];
            painter.add(Shape::line(pts.clone(), stroke));
            for p in [pts[0], pts[2]] {
                painter.circle_filled(p, stroke.width / 2.0, Color32::WHITE);
            }
            painter.circle_filled(pts[1], stroke.width / 2.0, Color32::WHITE);
        }
        ShieldGlyph::Alert => {
            let top = pos2(c.x, c.y - u * 0.20);
            let mid = pos2(c.x, c.y + u * 0.05);
            painter.add(Shape::line_segment([top, mid], stroke));
            painter.circle_filled(top, stroke.width / 2.0, Color32::WHITE);
            painter.circle_filled(mid, stroke.width / 2.0, Color32::WHITE);
            painter.circle_filled(pos2(c.x, c.y + u * 0.19), stroke.width * 0.62, Color32::WHITE);
        }
        ShieldGlyph::Pulse => {
            // Schwebende Punkte für „wird geprüft“
            for i in -1..=1 {
                painter.circle_filled(pos2(c.x + i as f32 * u * 0.14, c.y), u * 0.04, Color32::WHITE);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShieldGlyph {
    Check,
    Alert,
    Pulse,
}

/// Text mit Symbol (Phosphor) davor, vertikal zentriert in einer Zeile.
pub fn icon_text(ui: &mut Ui, icon: &str, text: &str, color: Color32, size: f32) -> Response {
    let font = theme::regular(size);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = size + 6.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(icon_w + galley.size().x, galley.size().y.max(size + 2.0)), Sense::hover());
    ui.painter().text(pos2(rect.min.x + size / 2.0, rect.center().y), Align2::CENTER_CENTER, icon, theme::icon_font(size), color);
    ui.painter().galley(pos2(rect.min.x + icon_w, rect.center().y - galley.size().y / 2.0), galley, color);
    resp
}

pub fn font_for_number(size: f32) -> FontId {
    theme::display(size)
}

/// Kleines getöntes Glas-Symbol (Icon in abgerundetem Quadrat).
pub fn icon_badge(ui: &mut Ui, size: f32, icon: &str, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon_badge(ui.painter(), rect, icon, color);
    resp
}

pub fn paint_icon_badge(painter: &egui::Painter, rect: Rect, icon: &str, color: Color32) {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let style = GlassStyle {
        radius: rect.width() * 0.34,
        fill: 0.05,
        sheen: 0.10,
        tint: Some(Color32::from_rgba_unmultiplied(r, g, b, 92)),
        rim: 1.0,
        shadow: 0.0,
        glow: 0.8,
    };
    painter.extend(glass::glass_shapes(rect, &style));
    let light = Rgba::from_color(color).mix(Rgba::white(1.0), 0.55).to_color();
    painter.text(rect.center(), Align2::CENTER_CENTER, icon, theme::icon_font(rect.width() * 0.48), light);
}

// ---------------------------------------------------------------------------------------------
// Weitere Bausteine
// ---------------------------------------------------------------------------------------------

/// Anklickbarer Text („Details anzeigen“).
pub fn link(ui: &mut Ui, text: &str) -> Response {
    let resp = ui.add(egui::Label::new(egui::RichText::new(text).font(theme::semibold(13.0)).color(theme::CYAN)).sense(Sense::click()));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Kleine Kennzahl: Wert über Beschriftung.
pub fn stat(ui: &mut Ui, value: &str, label: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(egui::RichText::new(value).font(theme::display(22.0)).color(theme::TEXT));
        ui.label(egui::RichText::new(label).font(theme::regular(12.5)).color(theme::TEXT_TERTIARY));
    });
}

pub fn verdict_chip(ui: &mut Ui, verdict: sentinel_engine::Verdict) -> Response {
    match verdict {
        sentinel_engine::Verdict::Malicious => chip(ui, "Schädlich", theme::RED),
        sentinel_engine::Verdict::Suspicious => chip(ui, "Verdächtig", theme::ORANGE),
        sentinel_engine::Verdict::Clean => chip(ui, "Sauber", theme::GREEN),
    }
}

/// Leerer Zustand: großes Symbol, Titel, Beschreibung – zentriert.
pub fn empty_state(ui: &mut Ui, icon: &str, title: &str, text: &str) {
    ui.add_space(26.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(76.0, 76.0), Sense::hover());
        paint_icon_badge(ui.painter(), rect, icon, theme::CYAN);
        ui.add_space(10.0);
        ui.label(egui::RichText::new(title).font(theme::semibold(17.0)).color(theme::TEXT));
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::regular(13.5)).color(theme::TEXT_SECONDARY)).wrap());
    });
    ui.add_space(26.0);
}

/// Hinweisband mit Symbol (z. B. „Prototyp: …“).
pub fn info_note(ui: &mut Ui, icon: &str, text: &str, color: Color32) {
    let font = theme::regular(13.0);
    let width = ui.available_width();
    let galley = ui.painter().layout(text.to_owned(), font, Color32::PLACEHOLDER, width - 64.0);
    let h = galley.size().y.max(18.0) + 24.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let style = GlassStyle {
        radius: 18.0_f32.min(h / 2.0),
        fill: 0.04,
        sheen: 0.03,
        tint: Some(Color32::from_rgba_unmultiplied(r, g, b, 40)),
        rim: 0.8,
        shadow: 0.0,
        glow: 0.0,
    };
    ui.painter().extend(glass::glass_shapes(rect, &style));
    let icon_color = Rgba::from_color(color).mix(Rgba::white(1.0), 0.45).to_color();
    ui.painter().text(pos2(rect.min.x + 24.0, rect.center().y), Align2::CENTER_CENTER, icon, theme::icon_font(18.0), icon_color);
    ui.painter().galley(pos2(rect.min.x + 46.0, rect.center().y - galley.size().y / 2.0), galley, theme::TEXT_SECONDARY);
}

/// Zahlenauswahl mit − und +. Gibt `true` zurück, wenn der Wert geändert wurde.
pub fn stepper(ui: &mut Ui, value: &mut u32, min: u32, max: u32, step: u32, unit: &str) -> bool {
    let mut changed = false;
    // feste Breite + eigenes Links-nach-rechts-Layout, damit die Reihenfolge auch in rechtsbündigen Zeilen stimmt
    let (rect, _) = ui.allocate_exact_size(vec2(36.0 + 8.0 + 92.0 + 8.0 + 36.0, 36.0), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    child.spacing_mut().item_spacing.x = 8.0;
    if icon_button(&mut child, crate::theme::icons::MINUS, Kind::Secondary, *value > min).clicked() {
        *value = value.saturating_sub(step).max(min);
        changed = true;
    }
    let text = if unit.is_empty() { value.to_string() } else { format!("{value} {unit}") };
    let (label_rect, _) = child.allocate_exact_size(vec2(92.0, 36.0), Sense::hover());
    child.painter().text(label_rect.center(), Align2::CENTER_CENTER, text, theme::semibold(15.0), theme::TEXT);
    if icon_button(&mut child, crate::theme::icons::PLUS, Kind::Secondary, *value < max).clicked() {
        *value = (*value + step).min(max);
        changed = true;
    }
    changed
}

/// Zeile mit Titel/Beschreibung links und beliebigem Steuerelement rechts. `control_w` ist die Breite des
/// Steuerelements; der Text links bekommt nur den restlichen Platz und umbricht, statt das Steuerelement zu überdecken.
pub fn setting_row<R>(ui: &mut Ui, title: &str, description: &str, control_w: f32, control: impl FnOnce(&mut Ui) -> R) -> R {
    let mut result = None;
    ui.horizontal(|ui| {
        let left_w = (ui.available_width() - control_w - 24.0).max(140.0);
        ui.vertical(|ui| {
            ui.set_width(left_w);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(egui::Label::new(egui::RichText::new(title).font(theme::semibold(15.0)).color(theme::TEXT)).wrap());
            if !description.is_empty() {
                ui.add(egui::Label::new(egui::RichText::new(description).font(theme::regular(13.0)).color(theme::TEXT_SECONDARY)).wrap());
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            result = Some(control(ui));
        });
    });
    result.expect("Steuerelement wurde gezeichnet")
}
