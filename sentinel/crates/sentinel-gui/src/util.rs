//! Kleine Hilfsfunktionen für Anzeige und Betriebssystem.

use std::path::Path;
use std::time::Duration;

pub fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{b} B") } else { format!("{} {}", format_decimal(v, 1), UNITS[u]) }
}

/// Deutsches Dezimalformat: `1,5`.
pub fn format_decimal(v: f64, digits: usize) -> String {
    format!("{v:.digits$}").replace('.', ",")
}

/// `12.345` mit Punkt als Tausendertrenner.
/// `1 Regel`, `2 Regeln`: gibt nur das passende Wort zurück.
pub fn plural(n: u64, singular: &'static str, plural: &'static str) -> &'static str {
    if n == 1 { singular } else { plural }
}

pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

pub fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Kürzt einen langen Pfad in der Mitte, sodass der Dateiname sichtbar bleibt.
pub fn shorten_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 8 {
        return s.to_string();
    }
    let keep = max_chars - 1;
    let tail = keep * 2 / 3;
    let head = keep - tail;
    format!("{}…{}", chars[..head].iter().collect::<String>(), chars[chars.len() - tail..].iter().collect::<String>())
}

/// Öffnet einen Ordner (oder zeigt die Datei) im Datei-Manager des Betriebssystems.
pub fn reveal_in_file_manager(path: &Path) {
    let dir = if path.is_dir() { path.to_path_buf() } else { path.parent().map(Path::to_path_buf).unwrap_or_default() };
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(&dir).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&dir).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1,5 KB");
        assert_eq!(format_count(1234567), "1.234.567");
        assert_eq!(format_count(12), "12");
        assert_eq!(format_duration(Duration::from_secs(125)), "2:05");
        assert_eq!(format_duration(Duration::from_secs(3725)), "1:02:05");
        assert_eq!(shorten_middle("/a/b/c", 40), "/a/b/c");
        let s = shorten_middle("/home/user/sehr/langer/pfad/zu/einer/datei.exe", 24);
        assert!(s.chars().count() <= 24 && s.ends_with("datei.exe") && s.contains('…'), "{s}");
    }
}
