//! Der animierte „Wallpaper“-Hintergrund. Das Glas liegt darüber, deshalb bestimmt dieser
//! Hintergrund, wie lebendig die Oberfläche wirkt. Er wird klein (CPU) berechnet und von der
//! Grafikkarte weich hochskaliert – das ergibt ohne Aufwand einen weichen, unscharfen Look.

use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions};

/// Stimmung des Hintergrunds – folgt dem Schutzstatus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Busy,
    Alert,
}

struct Blob {
    center: [f32; 2],
    amp: [f32; 2],
    speed: [f32; 2],
    phase: [f32; 2],
    radius: f32,
    strength: f32,
    /// Farbe je Stimmung: ruhig, beschäftigt, Alarm.
    colors: [[f32; 3]; 3],
}

pub struct Background {
    tex: Option<TextureHandle>,
    size: [usize; 2],
    blobs: Vec<Blob>,
    /// Gewichte der Stimmungen (glatt nachgeführt).
    mood: [f32; 3],
    last_render: f64,
}

impl Default for Background {
    fn default() -> Self {
        Self::new()
    }
}

fn rgb(r: u8, g: u8, b: u8) -> [f32; 3] {
    [f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]
}

impl Background {
    pub fn new() -> Self {
        let blobs = vec![
            Blob {
                center: [0.18, 0.22],
                amp: [0.10, 0.12],
                speed: [0.11, 0.07],
                phase: [0.0, 1.3],
                radius: 0.60,
                strength: 1.0,
                colors: [rgb(92, 76, 255), rgb(30, 110, 255), rgb(255, 64, 64)],
            },
            Blob {
                center: [0.82, 0.20],
                amp: [0.12, 0.10],
                speed: [0.08, 0.10],
                phase: [2.1, 0.4],
                radius: 0.54,
                strength: 0.98,
                colors: [rgb(0, 190, 255), rgb(0, 214, 255), rgb(255, 120, 30)],
            },
            Blob {
                center: [0.78, 0.82],
                amp: [0.10, 0.12],
                speed: [0.09, 0.06],
                phase: [4.0, 2.2],
                radius: 0.58,
                strength: 1.0,
                colors: [rgb(255, 64, 150), rgb(60, 90, 255), rgb(230, 30, 110)],
            },
            Blob {
                center: [0.22, 0.85],
                amp: [0.12, 0.08],
                speed: [0.07, 0.12],
                phase: [1.0, 3.6],
                radius: 0.52,
                strength: 0.95,
                colors: [rgb(28, 214, 168), rgb(0, 200, 200), rgb(180, 60, 220)],
            },
            Blob {
                center: [0.34, 0.56],
                amp: [0.10, 0.12],
                speed: [0.06, 0.05],
                phase: [0.6, 4.2],
                radius: 0.40,
                strength: 0.80,
                colors: [rgb(138, 82, 255), rgb(60, 140, 255), rgb(255, 90, 90)],
            },
            Blob {
                center: [0.52, 0.50],
                amp: [0.16, 0.14],
                speed: [0.05, 0.05],
                phase: [3.0, 5.0],
                radius: 0.30,
                strength: 0.55,
                colors: [rgb(255, 150, 60), rgb(120, 170, 255), rgb(255, 190, 70)],
            },
        ];
        Background { tex: None, size: [0, 0], blobs, mood: [1.0, 0.0, 0.0], last_render: f64::NEG_INFINITY }
    }

    /// Führt die Stimmung zeitlich weich an das Ziel heran. Gibt `true` zurück, solange sich noch etwas ändert.
    pub fn set_mood(&mut self, target: Mood, dt: f32) -> bool {
        let goal = match target {
            Mood::Calm => [1.0, 0.0, 0.0],
            Mood::Busy => [0.0, 1.0, 0.0],
            Mood::Alert => [0.0, 0.0, 1.0],
        };
        let k = 1.0 - (-dt * 2.2).exp();
        let mut moving = false;
        for (m, g) in self.mood.iter_mut().zip(goal) {
            let d = g - *m;
            if d.abs() > 0.002 {
                *m += d * k;
                moving = true;
            } else {
                *m = g;
            }
        }
        moving
    }

    /// Rendert die Textur neu (höchstens alle `min_interval` Sekunden) und lädt sie hoch.
    pub fn update(&mut self, ctx: &Context, time: f64, aspect: f32, animate: bool, min_interval: f64) {
        let need_size = {
            let w = 224usize;
            let h = ((w as f32 / aspect.clamp(0.8, 3.0)).round() as usize).clamp(96, 280);
            [w, h]
        };
        let size_changed = need_size != self.size;
        if !size_changed && self.tex.is_some() && time - self.last_render < min_interval {
            return;
        }
        self.size = need_size;
        self.last_render = time;
        let t = if animate { time as f32 } else { 0.0 };
        let image = self.render(need_size, t);
        match &mut self.tex {
            Some(tex) => tex.set(image, TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("sentinel-wallpaper", image, TextureOptions::LINEAR)),
        }
    }

    fn render(&self, [w, h]: [usize; 2], t: f32) -> ColorImage {
        let aspect = w as f32 / h as f32;
        // Blob-Positionen und -Farben für diesen Zeitpunkt
        struct Live {
            x: f32,
            y: f32,
            r2: f32,
            s: f32,
            c: [f32; 3],
        }
        let live: Vec<Live> = self
            .blobs
            .iter()
            .map(|b| {
                let x = b.center[0] + b.amp[0] * (t * b.speed[0] * std::f32::consts::TAU + b.phase[0]).sin();
                let y = b.center[1] + b.amp[1] * (t * b.speed[1] * std::f32::consts::TAU + b.phase[1]).cos();
                let mut c = [0.0f32; 3];
                for (m, col) in self.mood.iter().zip(b.colors.iter()) {
                    for i in 0..3 {
                        c[i] += m * col[i];
                    }
                }
                Live { x: x * aspect, y, r2: b.radius * b.radius, s: b.strength, c }
            })
            .collect();

        let base = [0.050f32, 0.062, 0.150];
        let mut pixels = Vec::with_capacity(w * h);
        for py in 0..h {
            let v = (py as f32 + 0.5) / h as f32;
            for px in 0..w {
                let u = (px as f32 + 0.5) / w as f32 * aspect;
                let mut col = base;
                for b in &live {
                    let dx = u - b.x;
                    let dy = v - b.y;
                    let x = ((dx * dx + dy * dy) / b.r2).min(1.0);
                    let f = 1.0 - x;
                    let wgt = f * f * f * b.s;
                    // Bildschirm-Mischung: weich, ohne auszubrennen
                    for (c, bc) in col.iter_mut().zip(b.c) {
                        *c = 1.0 - (1.0 - *c) * (1.0 - bc * wgt);
                    }
                }
                // Vignette
                let cx = (px as f32 / w as f32) - 0.5;
                let cy = (py as f32 / h as f32) - 0.5;
                let vig = 1.0 - 0.28 * (cx * cx + cy * cy) * 2.0;
                // minimales Dithering gegen Banding
                let n = ((px * 7919 + py * 104_729) % 251) as f32 / 251.0 - 0.5;
                let to8 = |c: f32| ((c * vig * 255.0 + n).clamp(0.0, 255.0)) as u8;
                pixels.push(Color32::from_rgb(to8(col[0]), to8(col[1]), to8(col[2])));
            }
        }
        ColorImage::new([w, h], pixels)
    }

    pub fn paint(&self, painter: &Painter, rect: Rect) {
        if let Some(tex) = &self.tex {
            painter.image(tex.id(), rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            painter.rect_filled(rect, 0.0, Color32::from_rgb(8, 11, 24));
        }
    }
}
