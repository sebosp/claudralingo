//! Uses of a Dutch word with their English, from [Tatoeba](https://tatoeba.org) (CC BY 2.0 FR),
//! for the words whose meanings have no example in the dictionary (see [`crate::dictionary`]).
//! Asked for when a word comes up in "Type your words", kept in `uses.json` in the folder of the
//! saves: a word is fetched once.
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use bevy::prelude::*;

/// A use: the Dutch sentence and its English.
pub type Use = (String, String);

/// The uses shown under a word.
const SHOWN: usize = 3;
/// The sentences asked for, the shortest [`SHOWN`] kept: short sentences are easier to read.
#[cfg_attr(any(target_arch = "wasm32", target_os = "android", target_os = "ios"), allow(dead_code))]
const ASKED: usize = 10;
/// Longer sentences are left out.
const MAX_CHARS: usize = 90;

/// The uses fetched and the ones on their way.
#[derive(Resource)]
pub struct Uses {
    done: HashMap<String, Vec<Use>>,
    pending: HashSet<String>,
    failed: HashSet<String>,
    sender: Sender<(String, Result<Vec<Use>, String>)>,
    receiver: Mutex<Receiver<(String, Result<Vec<Use>, String>)>>,
}

impl Default for Uses {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Uses { done: load(), pending: HashSet::new(), failed: HashSet::new(), sender, receiver: Mutex::new(receiver) }
    }
}

pub struct UsagePlugin;

impl Plugin for UsagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Uses>().add_systems(Update, receive);
    }
}

impl Uses {
    /// The uses of a Dutch word, asked for when they are not there yet: `None` while they are on
    /// their way, or when Tatoeba cannot be reached.
    pub fn of(&mut self, word: &str) -> Option<&[Use]> {
        if let Some(uses) = self.done.get(word) {
            return Some(uses);
        }
        if crate::translate::AVAILABLE && !self.failed.contains(word) && self.pending.insert(word.to_string()) {
            let sender = self.sender.clone();
            let word = word.to_string();
            std::thread::spawn(move || {
                let uses = fetch(&word);
                let _ = sender.send((word, uses));
            });
        }
        None
    }
}

fn receive(mut uses: ResMut<Uses>) {
    let results: Vec<_> = match uses.receiver.lock() {
        Ok(receiver) => receiver.try_iter().collect(),
        Err(_) => return,
    };
    if results.is_empty() {
        return;
    }
    for (word, result) in results {
        uses.pending.remove(&word);
        match result {
            Ok(found) => {
                uses.done.insert(word, found);
            }
            Err(e) => {
                log::warn!("tatoeba: {e}");
                uses.failed.insert(word);
            }
        }
    }
    save(&uses.done);
}

/// The search of Tatoeba: Dutch sentences with the word, each with an English translation.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn fetch(word: &str) -> Result<Vec<Use>, String> {
    let mut response = ureq::get("https://api.tatoeba.org/unstable/sentences")
        .query("lang", "nld")
        .query("q", format!("={word}"))
        .query("trans:lang", "eng")
        .query("sort", "relevance")
        .query("limit", ASKED.to_string())
        .call()
        .map_err(|e| e.to_string())?;
    let body = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
    parse(&body)
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn fetch(_word: &str) -> Result<Vec<Use>, String> {
    Err("no Tatoeba on this platform".into())
}

/// `{"data":[{"text":"Naar huis!","translations":[{"lang":"eng","text":"Home!"},...]},...]}`:
/// the shortest sentences with an English translation, the direct ones first.
#[cfg_attr(any(target_arch = "wasm32", target_os = "android", target_os = "ios"), allow(dead_code))]
fn parse(body: &str) -> Result<Vec<Use>, String> {
    let json: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let data = json.get("data").and_then(|d| d.as_array()).ok_or("no data in the answer")?;
    let mut uses: Vec<Use> = data
        .iter()
        .filter_map(|sentence| {
            let dutch = sentence.get("text")?.as_str()?.trim();
            // The translations are a list, or a list of lists (direct, then indirect) in some
            // versions of the API.
            let translations: Vec<&serde_json::Value> = match sentence.get("translations")?.as_array()? {
                list if list.iter().all(|t| t.is_array()) => list.iter().filter_map(|t| t.as_array()).flatten().collect(),
                list => list.iter().collect(),
            };
            let english = translations
                .iter()
                .filter(|t| t.get("lang").and_then(|l| l.as_str()) == Some("eng"))
                .min_by_key(|t| t.get("is_direct").and_then(|d| d.as_bool()) != Some(true))?
                .get("text")?
                .as_str()?
                .trim();
            (dutch.chars().count() <= MAX_CHARS && english.chars().count() <= MAX_CHARS).then(|| (dutch.to_string(), english.to_string()))
        })
        .collect();
    uses.sort_by_key(|(dutch, _)| dutch.chars().count());
    uses.dedup_by(|a, b| a.0 == b.0);
    uses.truncate(SHOWN);
    Ok(uses)
}

fn cache_path() -> Option<std::path::PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::progress::config_dir().map(|dir| dir.join("uses.json"));
    #[cfg(target_arch = "wasm32")]
    None
}

fn load() -> HashMap<String, Vec<Use>> {
    #[cfg(not(target_arch = "wasm32"))]
    return cache_path().and_then(|path| crate::saves::load(&path)).unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    HashMap::new()
}

fn save(done: &HashMap<String, Vec<Use>>) {
    if let Some(path) = cache_path()
        && let Ok(json) = serde_json::to_string(done)
        && let Err(e) = crate::vocab::write_save(&path, &json)
    {
        log::warn!("{}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_of_tatoeba() {
        let body = r#"{"data":[
            {"text":"Wat een huis.","translations":[{"lang":"eng","text":"Some house.","is_direct":true}]},
            {"text":"Naar huis!","translations":[{"lang":"fra","text":"À la maison !"},{"lang":"eng","text":"Home!","is_direct":true}]},
            {"text":"Zonder Engels.","translations":[{"lang":"deu","text":"Ohne Englisch."}]}
        ]}"#;
        let uses = parse(body).unwrap();
        assert_eq!(uses, vec![("Naar huis!".into(), "Home!".into()), ("Wat een huis.".into(), "Some house.".into())]);
    }
}
