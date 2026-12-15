//! Prozedural gezeichnetes Fenster-Symbol (kein Bild im Repository nötig).

/// RGBA-Pixel eines `size`×`size`-Symbols: Verlaufs-Kachel mit weißem Schild.
pub fn rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let ss = 3; // Supersampling
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = (x as f32 + (sx as f32 + 0.5) / ss as f32) / s;
                    let v = (y as f32 + (sy as f32 + 0.5) / ss as f32) / s;
                    let c = sample(u, v);
                    for i in 0..4 {
                        acc[i] += c[i];
                    }
                }
            }
            let n = (ss * ss) as f32;
            let idx = ((y * size + x) * 4) as usize;
            let a = acc[3] / n;
            for i in 0..3 {
                out[idx + i] = if a > 0.0 { ((acc[i] / n) / a * 255.0).clamp(0.0, 255.0) as u8 } else { 0 };
            }
            out[idx + 3] = (a * 255.0) as u8;
        }
    }
    out
}

fn inside_rounded_square(u: f32, v: f32) -> bool {
    let (cx, cy, half, r) = (0.5, 0.5, 0.47, 0.22);
    let dx = ((u - cx).abs() - (half - r)).max(0.0);
    let dy = ((v - cy).abs() - (half - r)).max(0.0);
    dx * dx + dy * dy <= r * r
}

fn inside_shield(u: f32, v: f32) -> bool {
    // Schild aus Halbbreite je Höhe: breit oben, spitz unten
    let top = 0.20;
    let bottom = 0.82;
    if v < top || v > bottom {
        return false;
    }
    let t = (v - top) / (bottom - top);
    let half = if t < 0.55 { 0.215 } else { 0.215 * (1.0 - ((t - 0.55) / 0.45).powf(1.6)).max(0.0) };
    (u - 0.5).abs() <= half
}

fn on_check(u: f32, v: f32) -> bool {
    let dist = |ax: f32, ay: f32, bx: f32, by: f32| {
        let (px, py) = (u - ax, v - ay);
        let (dx, dy) = (bx - ax, by - ay);
        let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        ((px - dx * t).powi(2) + (py - dy * t).powi(2)).sqrt()
    };
    dist(0.415, 0.505, 0.472, 0.565) < 0.026 || dist(0.472, 0.565, 0.60, 0.42) < 0.026
}

fn sample(u: f32, v: f32) -> [f32; 4] {
    if !inside_rounded_square(u, v) {
        return [0.0; 4];
    }
    // Verlauf indigo → cyan (diagonal)
    let t = ((u + v) * 0.5).clamp(0.0, 1.0);
    let base = [0.30 + (0.05 - 0.30) * t, 0.30 + (0.72 - 0.30) * t, 1.0];
    if on_check(u, v) {
        return [0.25, 0.45, 0.95, 1.0];
    }
    if inside_shield(u, v) {
        return [1.0, 1.0, 1.0, 1.0];
    }
    [base[0], base[1], base[2], 1.0]
}
