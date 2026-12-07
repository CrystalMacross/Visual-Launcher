//! The launcher's own log: one file per day in `logs/`, secrets masked, deleted after the retention period.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::{redact, Paths};

struct FileLogger {
    dir: PathBuf,
    file: Mutex<Option<(String, File)>>,
    echo: bool,
}

/// `(year, month, day, hour, minute, second)` in UTC.
pub fn utc_parts(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant's civil_from_days
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month, day, (rem / 3600) as u32, (rem % 3600 / 60) as u32, (rem % 60) as u32)
}

pub fn date_string(secs: u64) -> String {
    let (y, m, d, ..) = utc_parts(secs);
    format!("{y:04}-{m:02}-{d:02}")
}

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info && metadata.target().starts_with("cpvp")
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let now = crate::now_secs();
        let (y, mo, d, h, mi, s) = utc_parts(now);
        let line = redact::redact_patterns(&format!(
            "{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}Z {:<5} {}: {}\n",
            record.level(),
            record.target(),
            record.args()
        ));
        if self.echo {
            eprint!("{line}");
        }
        let date = date_string(now);
        let mut guard = self.file.lock().unwrap();
        if guard.as_ref().map(|(d, _)| d != &date).unwrap_or(true) {
            let _ = std::fs::create_dir_all(&self.dir);
            let mut options = OpenOptions::new();
            options.create(true).append(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            *guard = options.open(self.dir.join(format!("launcher-{date}.log"))).ok().map(|f| (date, f));
        }
        if let Some((_, file)) = guard.as_mut() {
            let _ = file.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {
        if let Some((_, file)) = self.file.lock().unwrap().as_mut() {
            let _ = file.flush();
        }
    }
}

/// Installs the logger (once per process).
pub fn init(paths: &Paths, echo: bool) {
    let logger = FileLogger { dir: paths.logs(), file: Mutex::new(None), echo };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(date_string(0), "1970-01-01");
        assert_eq!(date_string(951_782_400), "2000-02-29");
        assert_eq!(utc_parts(1_796_668_800), (2026, 12, 7, 18, 40, 0));
    }
}
