//! „Liquid Glass“-Primitive.
//!
//! egui kennt weder Hintergrundunschärfe noch Verlaufsstriche, deshalb werden die Flächen hier
//! als eigene Meshes aufgebaut:
//!
//! * **Füllung** – Fächer um den Mittelpunkt mit Farbverlauf pro Eckpunkt (Tönung + „Sheen“),
//!   am Rand 1 px Feder für saubere Kanten.
//! * **Rim-Light** – schmales Band entlang der Kontur, dessen Helligkeit vom Winkel zur Lichtquelle
//!   (oben links) abhängt: helle Ecken oben links, schwächer unten rechts – wie bei iOS 26.
//! * **Inneres Leuchten** – weiche Kante nach innen, wirkt wie die Dicke des Glases.
//! * **Schatten** – zwei überlagerte weiche Schatten (weit + Kontakt).
//!
//! Der Hintergrund liegt hinter dem Glas und scheint durch die transparente Füllung.

use egui::epaint::{CornerRadius, Mesh, Shadow};
use egui::{Color32, Painter, Pos2, Rect, Shape, Vec2, pos2, vec2};

/// Unvormultiplizierte Farbe in 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Rgba { r, g, b, a }
    }
    pub const fn white(a: f32) -> Self {
        Rgba::new(1.0, 1.0, 1.0, a)
    }
    pub fn from_color(c: Color32) -> Self {
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        Rgba::new(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0, f32::from(a) / 255.0)
    }
    pub fn to_color(self) -> Color32 {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        Color32::from_rgba_unmultiplied(q(self.r), q(self.g), q(self.b), q(self.a))
    }
    pub fn with_alpha(self, a: f32) -> Self {
        Rgba { a, ..self }
    }
    pub fn mul_alpha(self, k: f32) -> Self {
        Rgba { a: self.a * k, ..self }
    }
    pub fn mix(self, other: Rgba, t: f32) -> Rgba {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rgba::new(l(self.r, other.r), l(self.g, other.g), l(self.b, other.b), l(self.a, other.a))
    }
}

/// Geschlossene (oder offene) Kontur mit nach außen zeigenden Normalen.
#[derive(Clone, Debug)]
pub struct Outline {
    pub pts: Vec<Pos2>,
    pub nrm: Vec<Vec2>,
}

impl Outline {
    pub fn rounded_rect(rect: Rect, radius: f32) -> Outline {
        let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
        let n = ((r * 0.6).ceil() as usize).clamp(3, 22);
        let corners = [
            (pos2(rect.max.x - r, rect.min.y + r), -90.0f32),
            (pos2(rect.max.x - r, rect.max.y - r), 0.0),
            (pos2(rect.min.x + r, rect.max.y - r), 90.0),
            (pos2(rect.min.x + r, rect.min.y + r), 180.0),
        ];
        let mut pts = Vec::with_capacity(4 * (n + 1));
        let mut nrm = Vec::with_capacity(4 * (n + 1));
        for (center, start) in corners {
            for i in 0..=n {
                let a = (start + 90.0 * i as f32 / n as f32).to_radians();
                let dir = vec2(a.cos(), a.sin());
                pts.push(center + dir * r);
                nrm.push(dir);
            }
        }
        Outline { pts, nrm }
    }

    pub fn circle(center: Pos2, radius: f32) -> Outline {
        let n = ((radius * 1.6).ceil() as usize).clamp(28, 120);
        let mut pts = Vec::with_capacity(n);
        let mut nrm = Vec::with_capacity(n);
        for i in 0..n {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let dir = vec2(a.cos(), a.sin());
            pts.push(center + dir * radius);
            nrm.push(dir);
        }
        Outline { pts, nrm }
    }

    /// Beliebiges (konvexes oder sternförmiges) Polygon; Normalen werden aus den Nachbarkanten berechnet.
    pub fn polygon(pts: Vec<Pos2>) -> Outline {
        let n = pts.len();
        let area: f32 = (0..n)
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                a.x * b.y - b.x * a.y
            })
            .sum();
        // positive Fläche (y nach unten) = im Uhrzeigersinn -> Normale ist Kante gedreht um -90°
        let flip = if area >= 0.0 { 1.0 } else { -1.0 };
        let nrm = (0..n)
            .map(|i| {
                let prev = pts[(i + n - 1) % n];
                let next = pts[(i + 1) % n];
                let e1 = (pts[i] - prev).normalized();
                let e2 = (next - pts[i]).normalized();
                let n1 = vec2(e1.y, -e1.x) * flip;
                let n2 = vec2(e2.y, -e2.x) * flip;
                let sum = n1 + n2;
                if sum.length() < 1e-4 { n1 } else { sum.normalized() }
            })
            .collect();
        Outline { pts, nrm }
    }

    /// Wappenförmiger Schild in `rect`.
    pub fn shield(rect: Rect) -> Outline {
        fn cubic(p: [Pos2; 4], t: f32) -> Pos2 {
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            pos2(w[0] * p[0].x + w[1] * p[1].x + w[2] * p[2].x + w[3] * p[3].x, w[0] * p[0].y + w[1] * p[1].y + w[2] * p[2].y + w[3] * p[3].y)
        }
        let map = |x: f32, y: f32| pos2(rect.min.x + x * rect.width(), rect.min.y + y * rect.height());
        let right_shoulder = [map(0.50, 0.02), map(0.66, 0.13), map(0.80, 0.16), map(0.93, 0.14)];
        let right_bottom = [map(0.93, 0.48), map(0.93, 0.78), map(0.70, 0.92), map(0.50, 0.99)];
        let left_bottom = [map(0.50, 0.99), map(0.30, 0.92), map(0.07, 0.78), map(0.07, 0.48)];
        let left_shoulder = [map(0.07, 0.14), map(0.20, 0.16), map(0.34, 0.13), map(0.50, 0.02)];
        let mut pts = Vec::new();
        let steps = 22;
        for seg in [right_shoulder, right_bottom, left_bottom, left_shoulder] {
            for i in 0..steps {
                pts.push(cubic(seg, i as f32 / steps as f32));
            }
        }
        Outline::polygon(pts)
    }

    pub fn len(&self) -> usize {
        self.pts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }
}

/// Fächer-Füllung um `center` mit pro-Vertex-Farbe und weichem Außenrand (`feather` px).
pub fn fan_fill(out: &Outline, center: Pos2, color: &dyn Fn(Pos2) -> Rgba, feather: f32) -> Mesh {
    let n = out.len();
    let mut m = Mesh::default();
    m.reserve_vertices(n * 2 + 1);
    m.colored_vertex(center, color(center).to_color());
    for p in &out.pts {
        m.colored_vertex(*p, color(*p).to_color());
    }
    for i in 0..n {
        m.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % n) as u32);
    }
    if feather > 0.0 {
        let base = m.vertices.len() as u32;
        for i in 0..n {
            m.colored_vertex(out.pts[i] + out.nrm[i] * feather, Color32::TRANSPARENT);
        }
        for i in 0..n {
            let j = (i + 1) % n;
            m.add_triangle(1 + i as u32, 1 + j as u32, base + j as u32);
            m.add_triangle(1 + i as u32, base + j as u32, base + i as u32);
        }
    }
    m
}

/// Band entlang der Kontur. `profile` = `(Versatz entlang der Normalen, Alpha-Faktor)` von innen nach außen.
pub fn band(out: &Outline, profile: &[(f32, f32)], color: &dyn Fn(Pos2, Vec2) -> Rgba, closed: bool) -> Mesh {
    let n = out.len();
    let k = profile.len();
    let mut m = Mesh::default();
    if n < 2 || k < 2 {
        return m;
    }
    m.reserve_vertices(n * k);
    for i in 0..n {
        let c = color(out.pts[i], out.nrm[i]);
        for (off, am) in profile {
            m.colored_vertex(out.pts[i] + out.nrm[i] * *off, c.mul_alpha(*am).to_color());
        }
    }
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let j = (i + 1) % n;
        for s in 0..k - 1 {
            let a = (i * k + s) as u32;
            let b = (i * k + s + 1) as u32;
            let c = (j * k + s + 1) as u32;
            let d = (j * k + s) as u32;
            m.add_triangle(a, b, c);
            m.add_triangle(a, c, d);
        }
    }
    m
}

/// Lichtrichtung (zeigt zur Lichtquelle, oben links).
fn light_dir() -> Vec2 {
    vec2(-0.55, -0.83).normalized()
}

/// Helligkeit am Rand abhängig von der Normalen: oben links stark, unten rechts schwächer.
pub fn rim_factor(n: Vec2, top_pow: f32, bottom_pow: f32) -> (f32, f32) {
    let d = n.dot(light_dir());
    (d.max(0.0).powf(top_pow), (-d).max(0.0).powf(bottom_pow))
}

#[derive(Clone, Copy, Debug)]
pub struct GlassStyle {
    pub radius: f32,
    /// Grundtransparenz der Füllung (weiß, 0..1).
    pub fill: f32,
    /// Zusätzlicher Glanz am oberen Rand.
    pub sheen: f32,
    /// Farbige Tönung (Alpha = Stärke); `None` = neutrales Glas.
    pub tint: Option<Color32>,
    /// Stärke des Rim-Lights (1.0 = normal).
    pub rim: f32,
    /// Schattenstärke (0 = keiner).
    pub shadow: f32,
    /// Stärke des inneren Leuchtens.
    pub glow: f32,
}

impl GlassStyle {
    pub fn card() -> Self {
        GlassStyle { radius: 26.0, fill: 0.105, sheen: 0.09, tint: None, rim: 1.0, shadow: 1.0, glow: 1.0 }
    }
    pub fn sidebar() -> Self {
        GlassStyle { radius: 30.0, fill: 0.095, sheen: 0.085, tint: None, rim: 1.0, shadow: 1.2, glow: 1.0 }
    }
    pub fn control() -> Self {
        GlassStyle { radius: 19.0, fill: 0.13, sheen: 0.10, tint: None, rim: 1.1, shadow: 0.55, glow: 0.8 }
    }
    pub fn flat() -> Self {
        GlassStyle { radius: 14.0, fill: 0.07, sheen: 0.04, tint: None, rim: 0.7, shadow: 0.0, glow: 0.5 }
    }
    pub fn tinted(tint: Color32) -> Self {
        GlassStyle { tint: Some(tint), ..GlassStyle::control() }
    }
    pub fn with_radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
    pub fn brighter(mut self, amount: f32) -> Self {
        self.fill += amount;
        self.sheen += amount * 0.5;
        self
    }
}

/// Die Formen eines Glaskörpers in der richtigen Reihenfolge (Schatten → Füllung → Glanz → Glow → Rim).
pub fn glass_shapes(rect: Rect, st: &GlassStyle) -> Vec<Shape> {
    let outline = Outline::rounded_rect(rect, st.radius);
    glass_shapes_outline(&outline, rect, st)
}

pub fn glass_shapes_outline(outline: &Outline, rect: Rect, st: &GlassStyle) -> Vec<Shape> {
    let mut shapes: Vec<Shape> = Vec::with_capacity(6);
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let center = rect.center();

    // Schatten: weit + Kontakt (nur bei Rechteckkonturen mit Radius, sonst weicher Fallback)
    if st.shadow > 0.0 {
        let s = st.shadow;
        let radius = CornerRadius::from(st.radius.clamp(0.0, 120.0));
        shapes.push(
            Shadow {
                offset: [0, (12.0 * s) as i8],
                blur: (34.0 * s).min(60.0) as u8,
                spread: 0,
                color: Color32::from_black_alpha((78.0 * s.min(1.3)) as u8),
            }
            .as_shape(rect, radius)
            .into(),
        );
        shapes.push(
            Shadow { offset: [0, (2.0 * s) as i8], blur: (7.0 * s) as u8, spread: 0, color: Color32::from_black_alpha((46.0 * s.min(1.3)) as u8) }
                .as_shape(rect, radius)
                .into(),
        );
    }

    // Basisfüllung (immer ein weißer Grundton, damit Tönungen stufenlos aus neutralem Glas entstehen)
    let base_color = move |p: Pos2| -> Rgba {
        let v = ((p.y - rect.min.y) / h).clamp(0.0, 1.0);
        Rgba::white(st.fill * (0.9 + 0.2 * v))
    };
    shapes.push(Shape::mesh(fan_fill(outline, center, &base_color, 1.0)));
    if let Some(t) = st.tint {
        let t = Rgba::from_color(t);
        // getöntes Glas: Farbe bleibt kräftig, unten etwas dichter
        let tint_color = move |p: Pos2| -> Rgba {
            let v = ((p.y - rect.min.y) / h).clamp(0.0, 1.0);
            t.with_alpha((t.a * (0.86 + 0.14 * v)).clamp(0.0, 1.0))
        };
        shapes.push(Shape::mesh(fan_fill(outline, center, &tint_color, 1.0)));
    }

    // Glanz: oben hell, diagonales weiches Band
    let sheen_strength = st.sheen;
    let sheen = move |p: Pos2| -> Rgba {
        let u = ((p.x - rect.min.x) / w).clamp(0.0, 1.0);
        let v = ((p.y - rect.min.y) / h).clamp(0.0, 1.0);
        let top = (1.0 - v).powi(2) * sheen_strength;
        let diag = (-(((u + v) * 0.5 - 0.28) / 0.13).powi(2)).exp() * 0.03;
        Rgba::white((top + diag).clamp(0.0, 1.0))
    };
    shapes.push(Shape::mesh(fan_fill(outline, center, &sheen, 0.0)));

    // inneres Leuchten (Glasdicke)
    if st.glow > 0.0 {
        let g = st.glow;
        let depth = (st.radius * 0.55).clamp(6.0, 16.0);
        let glow = move |_p: Pos2, n: Vec2| -> Rgba {
            let (top, bottom) = rim_factor(n, 1.6, 2.2);
            Rgba::white(g * (0.035 + 0.13 * top + 0.07 * bottom))
        };
        shapes.push(Shape::mesh(band(outline, &[(-depth, 0.0), (-depth * 0.45, 0.45), (0.0, 1.0)], &glow, true)));
    }

    // Rim-Light
    if st.rim > 0.0 {
        let r = st.rim;
        let rim = move |_p: Pos2, n: Vec2| -> Rgba {
            let (top, bottom) = rim_factor(n, 2.4, 2.8);
            let a = r * (0.13 + 0.62 * top + 0.30 * bottom);
            // unten rechts leicht bläulich/violett – feine chromatische Kante
            let c = Rgba::white(1.0).mix(Rgba::new(0.74, 0.82, 1.0, 1.0), (bottom * 1.2).min(1.0));
            c.with_alpha(a.clamp(0.0, 1.0))
        };
        let wd = 0.65;
        shapes.push(Shape::mesh(band(outline, &[(-wd - 0.7, 0.0), (-wd, 1.0), (wd, 1.0), (wd + 0.7, 0.0)], &rim, true)));
    }
    shapes
}

/// Zeichnet einen Glaskörper direkt.
pub fn paint_glass(painter: &Painter, rect: Rect, st: &GlassStyle) {
    painter.extend(glass_shapes(rect, st));
}

/// Weicher Farbschein (radialer Verlauf) – z. B. hinter dem Schild.
pub fn glow_disc(center: Pos2, radius: f32, color: Color32, strength: f32) -> Shape {
    let outline = Outline::circle(center, radius);
    let c = Rgba::from_color(color);
    let m = fan_fill(
        &outline,
        center,
        &move |p: Pos2| {
            let d = ((p - center).length() / radius).clamp(0.0, 1.0);
            c.with_alpha(strength * (1.0 - d).powi(2))
        },
        0.0,
    );
    Shape::mesh(m)
}

/// Bogenband (Fortschrittsring) mit Verlauf entlang des Bogens und runden Enden.
pub fn arc_band(center: Pos2, radius: f32, width: f32, start: f32, sweep: f32, color_at: &dyn Fn(f32) -> Rgba) -> Vec<Shape> {
    let mut shapes = Vec::new();
    if sweep.abs() < 1e-3 {
        return shapes;
    }
    let steps = ((sweep.abs() * radius / 3.0).ceil() as usize).clamp(8, 240);
    let mut pts = Vec::with_capacity(steps + 1);
    let mut nrm = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = start + sweep * i as f32 / steps as f32;
        let dir = vec2(a.cos(), a.sin());
        pts.push(center + dir * radius);
        nrm.push(dir);
    }
    let outline = Outline { pts, nrm };
    let hw = width / 2.0;
    let total = steps as f32;
    // Vertexfarbe über Index → t; wir brauchen die Position, daher Suche über den Winkel
    let col = move |p: Pos2, _n: Vec2| -> Rgba {
        let a = (p - center).angle();
        let mut d = (a - start) % std::f32::consts::TAU;
        if d < 0.0 {
            d += std::f32::consts::TAU;
        }
        let t = if sweep >= 0.0 { d / sweep.abs() } else { 1.0 - d / sweep.abs() };
        color_at(t.clamp(0.0, 1.0))
    };
    let _ = total;
    shapes.push(Shape::mesh(band(&outline, &[(-hw - 0.7, 0.0), (-hw, 1.0), (hw, 1.0), (hw + 0.7, 0.0)], &col, false)));
    // runde Enden
    for (i, a) in [(0usize, start), (steps, start + sweep)] {
        let p = outline.pts[i];
        let c = color_at(if i == 0 { 0.0 } else { 1.0 });
        let _ = a;
        let cap = Outline::circle(p, hw);
        shapes.push(Shape::mesh(fan_fill(&cap, p, &move |_| c, 0.7)));
    }
    shapes
}
