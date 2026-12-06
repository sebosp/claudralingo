//! The JSON files of the configuration folder (`progress.json`, `words.json`, `sentences.json`,
//! `uses.json`, the guitar's files), read and written so that no save is ever lost:
//!
//! - **An unreadable file is set aside, never overwritten.** A file that does not parse (written
//!   by a newer version with a value this one does not know, or damaged) is renamed to
//!   `<name>.unreadable-<date>.json` before the app goes on without it, so the next save cannot
//!   replace it. On 2026-12-03 version 0.5.0 met `"mode": "Book"`, started from empty progress
//!   and saved over a month of sessions.
//! - **A daily backup.** The first save of a day copies the file as it was to
//!   `backups/<name>-<date>.json`; the last [`KEEP_DAYS`] backups of each file are kept.
//! - **Atomic writes.** A temporary file renamed over the old one, a crash while saving leaves
//!   the old file whole.
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

/// The daily backups kept of each file.
pub const KEEP_DAYS: usize = 14;

/// Reads and parses a save: `None` when it does not exist, or when it is unreadable, then set
/// aside first.
pub fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let json = std::fs::read_to_string(path).ok()?;
    parse_or_set_aside(path, &json)
}

/// Parses the text of a save read from `path`; when it does not parse, the file is set aside.
pub fn parse_or_set_aside<T: DeserializeOwned>(path: &Path, json: &str) -> Option<T> {
    match serde_json::from_str(json) {
        Ok(value) => Some(value),
        Err(err) => {
            let aside = set_aside(path);
            log::error!(
                "{} is unreadable ({err}), kept as {} and not overwritten",
                path.display(),
                aside.as_deref().map(|p| p.display().to_string()).unwrap_or_else(|| "?".into())
            );
            None
        }
    }
}

/// Renames an unreadable file out of the way, returns its new path.
fn set_aside(path: &Path) -> Option<PathBuf> {
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    let aside = path.with_file_name(format!("{}.unreadable-{stamp}.json", stem(path)));
    std::fs::rename(path, &aside).ok()?;
    Some(aside)
}

/// Writes a save: today's backup of the old file if there is none yet, then the new text
/// through a temporary file.
pub fn write(path: &Path, json: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    if path.exists() {
        backup(path, &chrono::Local::now().format("%Y-%m-%d").to_string());
    }
    let tmp = path.with_file_name(format!("{}.json.tmp", stem(path)));
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

/// Copies the file to `backups/<name>-<day>.json` once a day, drops the oldest backups.
fn backup(path: &Path, day: &str) {
    let Some(dir) = path.parent().map(|d| d.join("backups")) else { return };
    let name = stem(path);
    let target = dir.join(format!("{name}-{day}.json"));
    if target.exists() {
        return;
    }
    if let Err(err) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(path, &target)) {
        log::warn!("No backup of {}: {err}", path.display());
        return;
    }
    // `<name>-YYYY-MM-DD.json` sorts by date.
    let prefix = format!("{name}-");
    let mut backups: Vec<PathBuf> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix(&prefix)).is_some_and(|rest| is_day_json(rest))
        })
        .collect();
    backups.sort();
    let excess = backups.len().saturating_sub(KEEP_DAYS);
    for old in &backups[..excess] {
        let _ = std::fs::remove_file(old);
    }
}

/// `YYYY-MM-DD.json`, so that `words-` does not take the backups of a `words-x.json`.
fn is_day_json(rest: &str) -> bool {
    let b = rest.as_bytes();
    rest.len() == 15
        && rest.ends_with(".json")
        && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn stem(path: &Path) -> String {
    path.file_stem().and_then(|s| s.to_str()).unwrap_or("save").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("claudralingo-saves-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[derive(serde::Deserialize, Debug, PartialEq)]
    enum Mode {
        Basic,
    }

    #[derive(serde::Deserialize, Debug)]
    struct Old {
        #[allow(dead_code)]
        mode: Mode,
    }

    #[test]
    fn an_unreadable_file_is_set_aside_and_survives_the_next_save() {
        let dir = scratch("aside");
        let path = dir.join("progress.json");
        std::fs::write(&path, r#"{"mode":"Book"}"#).unwrap();
        assert!(load::<Old>(&path).is_none());
        assert!(!path.exists());
        write(&path, r#"{"mode":"Basic"}"#).unwrap();
        let kept: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        let aside = kept.iter().find(|n| n.starts_with("progress.unreadable-")).expect("set aside");
        assert_eq!(std::fs::read_to_string(dir.join(aside)).unwrap(), r#"{"mode":"Book"}"#);
        assert!(load::<Old>(&path).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_backup_a_day_and_only_the_last_ones_kept() {
        let dir = scratch("backups");
        let path = dir.join("words.json");
        std::fs::write(&path, "1").unwrap();
        for day in 1..=KEEP_DAYS + 3 {
            backup(&path, &format!("2026-11-{day:02}"));
        }
        // A second save the same day keeps the first copy of that day.
        std::fs::write(&path, "2").unwrap();
        backup(&path, &format!("2026-11-{:02}", KEEP_DAYS + 3));
        // Another file's backups are not counted with these.
        std::fs::write(dir.join("backups/words-extra-2026-01-01.json"), "x").unwrap();
        let mut names: Vec<String> =
            std::fs::read_dir(dir.join("backups")).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names.len(), KEEP_DAYS + 1);
        assert_eq!(names[0], "words-2026-11-04.json");
        assert_eq!(std::fs::read_to_string(dir.join("backups").join(format!("words-2026-11-{:02}.json", KEEP_DAYS + 3))).unwrap(), "1");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
