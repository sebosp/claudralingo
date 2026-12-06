//! Local saves of the guitar: the songs as JSON files in claudralingo's configuration directory
//! (the private storage of the app on Android), the `localStorage` of the browser on the web.
//! The settings and the progress are part of claudralingo's progress file, see
//! [`crate::progress::Progress::guitar`]: a save of them raises [`take_save_wanted`], and
//! `crate::guitar::mirror` saves the file. The files of the old guitar-exercises app are read
//! when claudralingo has none: the saves move over on the first run.
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Reads a saved value, `None` when there is none or it is unreadable.
pub fn load<T: DeserializeOwned>(name: &str) -> Option<T> {
    let json = backend::read(name)?;
    // claudralingo's own file is set aside when unreadable, never overwritten (`crate::saves`).
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = backend::config_dir().map(|dir| dir.join(format!("{name}.json"))).filter(|p| p.exists()) {
        return crate::saves::parse_or_set_aside(&path, &json);
    }
    match serde_json::from_str(&json) {
        Ok(value) => Some(value),
        Err(err) => {
            warn!("Ignoring the unreadable {name}: {err}");
            None
        }
    }
}

/// The saves kept in claudralingo's progress file, not in files of their own.
pub const IN_PROGRESS_FILE: [&str; 2] = ["settings", "progress"];

static SAVE_WANTED: AtomicBool = AtomicBool::new(false);

/// The settings or the progress asked to be saved since the last call.
pub fn take_save_wanted() -> bool {
    SAVE_WANTED.swap(false, Ordering::Relaxed)
}

pub fn save<T: Serialize>(name: &str, value: &T) {
    if IN_PROGRESS_FILE.contains(&name) {
        SAVE_WANTED.store(true, Ordering::Relaxed);
        return;
    }
    match serde_json::to_string_pretty(value) {
        Ok(json) => backend::write(name, &json),
        Err(err) => error!("Unable to serialize the {name}: {err}"),
    }
}

/// Forgets a saved value.
pub fn remove(name: &str) {
    backend::remove(name);
}

/// The folder whose Guitar Pro files are imported, on the devices with files.
#[cfg(not(target_arch = "wasm32"))]
pub fn songs_folder() -> Option<std::path::PathBuf> {
    backend::config_dir().map(|dir| dir.join("songs"))
}

/// The folder of the old guitar-exercises app, read too.
#[cfg(not(target_arch = "wasm32"))]
pub fn old_songs_folder() -> Option<std::path::PathBuf> {
    backend::old_config_dir().map(|dir| dir.join("songs"))
}

pub fn now_unix_seconds() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (js_sys::Date::now() / 1000.0) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use std::path::PathBuf;

    use bevy::prelude::*;

    /// Claudralingo's.
    pub fn config_dir() -> Option<PathBuf> {
        crate::progress::config_dir()
    }

    /// The old guitar-exercises app's.
    pub fn old_config_dir() -> Option<PathBuf> {
        // The private storage of the app.
        #[cfg(target_os = "android")]
        {
            return bevy::android::ANDROID_APP.get().and_then(|app| app.internal_data_path());
        }
        #[cfg(target_os = "ios")]
        {
            return std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/guitar-exercises"));
        }
        #[cfg(target_os = "macos")]
        {
            return std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/guitar-exercises"));
        }
        #[cfg(target_os = "windows")]
        {
            return std::env::var_os("APPDATA").map(|appdata| PathBuf::from(appdata).join("guitar-exercises"));
        }
        #[allow(unreachable_code)]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("guitar-exercises"))
    }

    pub fn read(name: &str) -> Option<String> {
        let file = format!("{name}.json");
        std::fs::read_to_string(config_dir()?.join(&file)).ok().or_else(|| std::fs::read_to_string(old_config_dir()?.join(&file)).ok())
    }

    pub fn remove(name: &str) {
        if let Some(dir) = config_dir() {
            let _ = std::fs::remove_file(dir.join(format!("{name}.json")));
        }
    }

    pub fn write(name: &str, json: &str) {
        let Some(dir) = config_dir() else {
            warn!("No configuration directory, the {name} is not saved");
            return;
        };
        let path = dir.join(format!("{name}.json"));
        // A daily backup, then a temporary file renamed over the old one.
        if let Err(err) = crate::saves::write(&path, json) {
            error!("Unable to save {}: {err}", path.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod backend {
    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn read(name: &str) -> Option<String> {
        let storage = local_storage()?;
        storage.get_item(&format!("claudralingo.guitar.{name}")).ok().flatten().or_else(|| storage.get_item(&format!("guitar-exercises.{name}")).ok().flatten())
    }

    pub fn remove(name: &str) {
        if let Some(storage) = local_storage() {
            let _ = storage.remove_item(&format!("claudralingo.guitar.{name}"));
        }
    }

    pub fn write(name: &str, json: &str) {
        if let Some(storage) = local_storage() {
            let _ = storage.set_item(&format!("claudralingo.guitar.{name}"), json);
        }
    }
}
