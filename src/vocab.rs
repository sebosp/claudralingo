//! The words marked while reading a translated text, as with a marker pen (LingQ, Readlang): a
//! click marks a word, a drag across words marks them together ("op de hoogte"), Ctrl and a click
//! add a word to the ones marked last, for the verbs whose parts are apart ("ging … heen"). A
//! click on a marked word unmarks it. Each one is kept with its English (translated together) and
//! the sentence it came from, highlighted wherever it comes again until [`crate::matching`] knows
//! it well. The marks of a lesson wait until its end: then they are kept in `words.json` in the
//! folder of the saves and listed with their English under the results; a lesson left before its
//! end drops them (a word marked by mistake).
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::Exercise;
use crate::klavaro::UPSYM;
use crate::progress::Progress;

/// The number of words marked, for the lesson list (built without the resources).
pub static MARKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The number of sentences the words were marked in, for the lesson list.
pub static SENTENCES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The sentence of "Your sentences" of now: as typed, with the `word`s marked in it.
pub static SENTENCE: std::sync::Mutex<Option<(String, Vec<String>)>> = std::sync::Mutex::new(None);

/// The level of a word known well: no longer highlighted, last in the games.
pub const KNOWN: u8 = 5;

/// The words of a round of "Type your words", each typed [`DRILL_TIMES`] times with its English.
pub const DRILL_WORDS: usize = 5;
pub const DRILL_TIMES: usize = 5;

/// The words of the round of "Type your words" of now, by their `word`, one a line of its text.
pub static DRILLED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Shown between the parts of a verb that are apart.
pub const GAP: &str = " … ";

/// A word, or words together, marked in a text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Word {
    /// As shown in the games, in small letters: "kwam", "op de hoogte", "ging … heen".
    pub word: String,
    /// The words of it, in small letters and in their order; empty for a single word (`word`).
    pub parts: Vec<String>,
    /// The language of the text, ISO 639-1: "nl".
    pub language: String,
    pub english: Option<String>,
    /// The base form, from [`crate::dictionary`]: "huis" for "huizen", "heengaan" for
    /// "ging … heen"; the word itself when it is one or the dictionary does not know it, empty
    /// before it was looked up.
    pub lemma: String,
    /// What the word is of its base form: "plural", "past tense"; empty for the base form.
    pub form: String,
    /// The English meanings of the dictionary, the likeliest first.
    pub meanings: Vec<String>,
    /// The sentence of the text it was marked in, and its English.
    pub sentence: String,
    pub sentence_english: Option<String>,
    /// 0 new, one more for each match at the first try, back to 0 on a miss; [`KNOWN`] at the top.
    pub level: u8,
    pub plays: u32,
    /// When it was last played and when it was marked, in seconds since 1970.
    pub last: u64,
    pub added: u64,
}

impl Default for Word {
    fn default() -> Self {
        Word {
            word: String::new(),
            parts: Vec::new(),
            language: String::new(),
            english: None,
            lemma: String::new(),
            form: String::new(),
            meanings: Vec::new(),
            sentence: String::new(),
            sentence_english: None,
            level: 0,
            plays: 0,
            last: 0,
            added: 0,
        }
    }
}

impl Word {
    /// The words of it, one for a single word.
    pub fn parts(&self) -> Vec<&str> {
        if self.parts.is_empty() { vec![self.word.as_str()] } else { self.parts.iter().map(String::as_str).collect() }
    }

    /// What is given to the translation: the words together, without the gap.
    fn to_translate(&self) -> String {
        self.parts().join(" ")
    }

    /// As the games and the lists show it: its base form ("huis"), the word marked when the
    /// dictionary does not know it.
    pub fn base(&self) -> &str {
        if self.lemma.is_empty() { &self.word } else { &self.lemma }
    }

    /// Looks the word up in the Dutch dictionary: its base form, its meanings, and the English
    /// of the games, short ("house"). The words the dictionary does not know keep the English of
    /// Google Translate.
    pub fn look_up(&mut self) {
        self.lemma = self.word.clone();
        if self.language != "nl" {
            return;
        }
        let Some(entry) = crate::dictionary::look_up_parts(&self.parts()) else {
            return;
        };
        // A compound split in two: Google Translate says it better ("right boot").
        if !entry.compound {
            self.english = Some(short_english(&entry.meanings[0]));
        }
        self.lemma = entry.lemma;
        self.form = entry.form;
        self.meanings = entry.meanings;
    }
}

/// The text of "Type your words": [`DRILL_WORDS`] of the marked words, the weakest first as in
/// Match, a line each: its base form and its English [`DRILL_TIMES`] times ("huis house huis
/// house huis house huis house huis house"). The characters the keyboard does not have are left out of the English.
pub fn draw_drill(typeable: &dyn Fn(char) -> bool) -> String {
    let vocab = Vocab::load();
    let picked = crate::matching::pick(&vocab, DRILL_WORDS);
    let mut drilled = Vec::new();
    let mut text = String::new();
    for i in picked {
        let word = &vocab.words[i];
        let english: String = word.english.as_deref().unwrap_or_default().replace(['’', '‘'], "'").chars().filter(|c| *c == ' ' || typeable(*c)).collect();
        // Its first gloss, typed five times ("domestic cat, pussy" is "domestic cat"): the card
        // under the text shows the others.
        let english = english.split([',', ';']).next().unwrap_or_default();
        let english = english.split_whitespace().collect::<Vec<_>>().join(" ");
        let base = word.base();
        if english.is_empty() || !base.chars().all(|c| c == ' ' || typeable(c)) {
            continue;
        }
        let line = vec![format!("{base} {english}"); DRILL_TIMES].join(" ");
        text.push_str(&format!("{line}{UPSYM}\n"));
        drilled.push(word.word.clone());
    }
    if let Ok(mut d) = DRILLED.lock() {
        *d = drilled;
    }
    if text.is_empty() {
        text = format!("mark words in a translated text to type them here{UPSYM}\n");
    }
    text
}

/// The text of "Your sentences": one of the sentences the words were marked in, at random, not
/// the one of last time; the characters the keyboard does not have left out.
pub fn draw_sentence(typeable: &dyn Fn(char) -> bool) -> String {
    let vocab = Vocab::load();
    let sentences = vocab.sentences();
    let last = SENTENCE.lock().ok().and_then(|s| s.as_ref().map(|(s, _)| s.clone()));
    let clean = |s: &str| -> String {
        let s: String = s.replace(['’', '‘'], "'").replace(['“', '”', '„'], "\"").chars().filter(|c| *c == ' ' || typeable(*c)).collect();
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut choices: Vec<&(&str, Vec<&Word>)> = sentences.iter().filter(|(s, _)| Some(clean(s)) != last).collect();
    if choices.is_empty() {
        choices = sentences.iter().collect();
    }
    let Some((sentence, words)) = (!choices.is_empty()).then(|| choices[fastrand::usize(..choices.len())]) else {
        if let Ok(mut s) = SENTENCE.lock() {
            *s = None;
        }
        return format!("mark words in a translated text to type their sentences here{UPSYM}\n");
    };
    let typed = clean(sentence);
    if let Ok(mut s) = SENTENCE.lock() {
        *s = Some((typed.clone(), words.iter().map(|w| w.word.clone()).collect()));
    }
    format!("{typed}{UPSYM}\n")
}

/// The language of the marks in the text of now: the one of the translation shown, Dutch for
/// "Your sentences".
pub fn marking_language(progress: &Progress) -> Option<&'static str> {
    crate::translate::wanted(progress).or((progress.mode == crate::progress::ExerciseMode::Sentences).then_some("nl"))
}

/// The first sense of a meaning, without its article: "a house, home; residence" is
/// "house, home".
fn short_english(meaning: &str) -> String {
    let first = meaning.split(';').next().unwrap_or(meaning).trim();
    let first = ["a ", "an ", "the "].iter().find_map(|a| first.strip_prefix(a)).unwrap_or(first);
    first.to_string()
}

/// The marked words.
#[derive(Resource, Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Vocab {
    /// The words kept.
    pub words: Vec<Word>,
    /// The words marked in the lesson of now, kept at its end.
    #[serde(skip)]
    pub pending: Vec<Word>,
    /// The words kept that were unmarked in the lesson of now, by their `word`: dropped at its end.
    #[serde(skip)]
    pub dropped: Vec<String>,
    /// The words marked in the lesson just ended, by their `word`: listed under its results.
    #[serde(skip)]
    pub lesson: Vec<String>,
}

/// The marker pen on the text, by the index of the character under the pointer.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub enum Marker {
    /// The button pressed on a character.
    Press(usize),
    /// Dragged over a character.
    Over(usize),
    /// The button released: a click, or the end of a drag.
    Release,
}

/// The stroke of the marker being drawn: from the character pressed to the one under it now.
#[derive(Resource, Default)]
struct Stroke(Option<(usize, usize)>);

pub struct VocabPlugin;

impl Plugin for VocabPlugin {
    fn build(&self, app: &mut App) {
        if crate::translate::AVAILABLE {
            crate::dictionary::warm_up();
        }
        app.insert_resource(Vocab::load())
            .init_resource::<Stroke>()
            .add_message::<Marker>()
            // After the text is built: the highlights are children of its characters.
            .add_systems(Update, (end_of_lesson, mark, fill_translations, highlight).chain().after(crate::prompt::PromptSystems));
    }
}

/// Seconds since 1970; 0 in the browser, which has no translation and keeps no words.
pub fn now() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    return std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    #[cfg(target_arch = "wasm32")]
    0
}

impl Vocab {
    fn path() -> Option<std::path::PathBuf> {
        #[cfg(not(target_arch = "wasm32"))]
        return crate::progress::config_dir().map(|dir| dir.join("words.json"));
        #[cfg(target_arch = "wasm32")]
        None
    }

    fn read(path: &std::path::Path) -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        return crate::saves::load(path);
        #[cfg(target_arch = "wasm32")]
        std::fs::read_to_string(path).ok().and_then(|json| serde_json::from_str(&json).ok())
    }

    pub fn load() -> Self {
        let mut vocab: Vocab =
            Self::path().and_then(|path| Self::read(&path)).unwrap_or_default();
        vocab.count();
        // The words kept before the dictionary: looked up once.
        let mut changed = false;
        if vocab.words.iter().any(|w| w.lemma.is_empty()) {
            vocab.words.iter_mut().filter(|w| w.lemma.is_empty()).for_each(Word::look_up);
            changed = true;
        }
        // The preview of 2026-11-23 gave a compound the English of its parts, to type: Google's
        // again ("recht (straight) + laars (boot)" is "right boot").
        for word in vocab.words.iter_mut() {
            if let Some(parts) = word.meanings.first().filter(|m| m.contains(" + ") && word.english.as_deref() == Some(short_english(m).as_str())) {
                log::info!("{}: the English of {parts} asked again", word.word);
                word.english = None;
                changed = true;
            }
        }
        if changed {
            vocab.save();
        }
        vocab
    }

    /// The sentences the words were marked in, each once, with the words marked in it.
    pub fn sentences(&self) -> Vec<(&str, Vec<&Word>)> {
        let mut sentences: Vec<(&str, Vec<&Word>)> = Vec::new();
        for word in self.words.iter().filter(|w| !w.sentence.trim().is_empty()) {
            match sentences.iter_mut().find(|(s, _)| *s == word.sentence) {
                Some((_, words)) => words.push(word),
                None => sentences.push((&word.sentence, vec![word])),
            }
        }
        sentences
    }

    fn count(&self) {
        MARKED.store(self.words.len(), std::sync::atomic::Ordering::Relaxed);
        SENTENCES.store(self.sentences().len(), std::sync::atomic::Ordering::Relaxed);
    }

    pub fn save(&self) {
        self.count();
        if let Some(path) = Self::path()
            && let Ok(json) = serde_json::to_string_pretty(self)
            && let Err(e) = write_save(&path, &json)
        {
            log::warn!("{}: {e}", path.display());
        }
    }

    pub fn find(&self, word: &str, language: &str) -> Option<usize> {
        self.words.iter().position(|w| w.word == word && w.language == language)
    }

    /// Unmarks a word: dropped from the lesson's marks, or from the words kept at the end of
    /// the lesson.
    pub fn unmark(&mut self, word: &str, language: &str) {
        if let Some(i) = self.pending.iter().position(|w| w.word == word && w.language == language) {
            self.pending.remove(i);
        } else if self.find(word, language).is_some() && !self.dropped.iter().any(|d| d == word) {
            self.dropped.push(word.to_string());
        }
    }

    /// The marked words as the text shows them: the ones kept and not unmarked, and the ones of
    /// the lesson.
    pub fn visible(&self, language: &str) -> Vec<&Word> {
        self.words
            .iter()
            .filter(|w| !self.dropped.contains(&w.word))
            .chain(&self.pending)
            .filter(|w| w.language == language && w.level < KNOWN)
            .collect()
    }

    /// The end of a lesson: its marks kept, its unmarks done, saved.
    pub fn commit(&mut self) {
        self.lesson = self.pending.iter().map(|w| w.word.clone()).collect();
        if self.pending.is_empty() && self.dropped.is_empty() {
            return;
        }
        let dropped = std::mem::take(&mut self.dropped);
        self.words.retain(|w| !dropped.contains(&w.word));
        for word in std::mem::take(&mut self.pending) {
            if self.find(&word.word, &word.language).is_none() {
                self.words.push(word);
            }
        }
        self.save();
    }

    /// A lesson left before its end: its marks and unmarks forgotten.
    pub fn discard(&mut self) {
        self.pending.clear();
        self.dropped.clear();
    }

    /// Marks the words (one or several, `apart` when other words are between them) in the lesson
    /// of now, or unmarks them when they were marked: true when they are marked now.
    pub fn toggle_words(&mut self, words: &[String], apart: bool, language: &str, sentence: &str) -> bool {
        let parts: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let shown = parts.join(if apart { GAP } else { " " });
        if let Some(i) = self.dropped.iter().position(|d| *d == shown) {
            // Unmarked by mistake: marked again.
            self.dropped.remove(i);
            return true;
        }
        if self.pending.iter().any(|w| w.word == shown && w.language == language) || self.find(&shown, language).is_some() {
            self.unmark(&shown, language);
            return false;
        }
        let parts = if parts.len() > 1 { parts } else { Vec::new() };
        let mut word = Word { word: shown, parts, language: language.into(), sentence: sentence.into(), added: now(), ..default() };
        word.look_up();
        self.pending.push(word);
        true
    }

    /// One word, see [`Vocab::toggle_words`].
    pub fn toggle(&mut self, word: &str, language: &str, sentence: &str) -> bool {
        self.toggle_words(&[word.to_string()], false, language, sentence)
    }

    /// Adds a word to the words marked last (Ctrl and a click): "ging" then "heen" is "ging … heen".
    fn extend_last(&mut self, word: &str, language: &str) {
        let Some(last) = self.pending.iter_mut().rev().find(|w| w.language == language) else {
            return;
        };
        let mut parts: Vec<String> = last.parts().iter().map(|p| p.to_string()).collect();
        parts.push(word.to_lowercase());
        last.word = parts.join(GAP);
        last.parts = parts;
        // Looked up and translated again, together.
        last.english = None;
        last.meanings.clear();
        last.form.clear();
        last.look_up();
    }

}

/// Is a character part of a word: the letters and an apostrophe inside ("zo'n").
fn in_word(text: &[char], i: usize) -> bool {
    let c = text[i];
    c.is_alphabetic()
        || (c == '\'' && i > 0 && i + 1 < text.len() && text[i - 1].is_alphabetic() && text[i + 1].is_alphabetic())
}

/// The word around the character `i`: its start and end, `None` off a word.
pub fn word_at(text: &[char], i: usize) -> Option<(usize, usize)> {
    if i >= text.len() || !in_word(text, i) {
        return None;
    }
    let mut start = i;
    while start > 0 && in_word(text, start - 1) {
        start -= 1;
    }
    let mut end = i + 1;
    while end < text.len() && in_word(text, end) {
        end += 1;
    }
    Some((start, end))
}

/// The words between two characters, both included: their start and end.
pub fn words_between(text: &[char], a: usize, b: usize) -> Vec<(usize, usize)> {
    let (from, to) = (a.min(b), a.max(b).min(text.len().saturating_sub(1)));
    let mut words = Vec::new();
    let mut i = from;
    while i <= to {
        match word_at(text, i) {
            Some((start, end)) => {
                words.push((start, end));
                i = end;
            }
            None => i += 1,
        }
    }
    words
}

fn ends_sentence(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | UPSYM | '\n')
}

/// The sentence around the character `i`: its start and end.
fn sentence_range(text: &[char], i: usize) -> (usize, usize) {
    let mut start = i.min(text.len());
    while start > 0 && !ends_sentence(text[start - 1]) {
        start -= 1;
    }
    // The closing quote of the sentence before, right after its full stop.
    if start > 0 && matches!(text[start - 1], '.' | '!' | '?') {
        while start < i && matches!(text[start], '\'' | '"' | '’' | '”' | '»') {
            start += 1;
        }
    }
    let mut end = i;
    while end < text.len() && !ends_sentence(text[end]) {
        end += 1;
    }
    if end < text.len() && matches!(text[end], '.' | '!' | '?') {
        end += 1;
        // The closing quote of a sentence said.
        while end < text.len() && matches!(text[end], '\'' | '"' | '’' | '”' | '»') {
            end += 1;
        }
    }
    (start, end)
}

/// The sentence around the character `i`, on one line.
pub fn sentence_at(text: &[char], i: usize) -> String {
    let (start, end) = sentence_range(text, i);
    text[start..end].iter().map(|c| if *c == '\n' || *c == UPSYM { ' ' } else { *c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The places of the marked words in a text: the start and end of each word of them, with the
/// index of the marked word. A single word everywhere; several words where they all come, in
/// their order, in one sentence (next to each other or apart).
pub fn marked_places(text: &[char], marked_words: &[&Word]) -> Vec<(usize, usize, usize)> {
    let mut words: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        match word_at(text, i) {
            Some((start, end)) => {
                words.push((start, end, text[start..end].iter().collect::<String>().to_lowercase()));
                i = end;
            }
            None => i += 1,
        }
    }
    let mut places = Vec::new();
    for (index, marked) in marked_words.iter().enumerate() {
        let parts = marked.parts();
        if parts.len() == 1 {
            places.extend(words.iter().filter(|(_, _, w)| *w == parts[0]).map(|(s, e, _)| (*s, *e, index)));
            continue;
        }
        // Each sentence that has the first part: the others after it, in the same sentence.
        let mut k = 0;
        while k < words.len() {
            if words[k].2 != parts[0] {
                k += 1;
                continue;
            }
            let (_, sentence_end) = sentence_range(text, words[k].0);
            let mut found = vec![k];
            let mut next = k + 1;
            for part in &parts[1..] {
                match (next..words.len()).take_while(|j| words[*j].0 < sentence_end).find(|j| words[*j].2 == *part) {
                    Some(j) => {
                        found.push(j);
                        next = j + 1;
                    }
                    None => break,
                }
            }
            if found.len() == parts.len() {
                places.extend(found.iter().map(|j| (words[*j].0, words[*j].1, index)));
                k = next;
            } else {
                k += 1;
            }
        }
    }
    places
}

/// The marker pen on a translated text: a stroke marks the words under it, or unmarks the ones
/// a click falls on; Ctrl adds the word to the ones marked last.
fn mark(
    mut markers: MessageReader<Marker>,
    mut stroke: ResMut<Stroke>,
    exercise: Res<Exercise>,
    progress: Res<Progress>,
    keys: Res<ButtonInput<KeyCode>>,
    mut vocab: ResMut<Vocab>,
) {
    let Some(language) = marking_language(&progress) else {
        markers.clear();
        stroke.0 = None;
        return;
    };
    let text = &exercise.tutor.text;
    for marker in markers.read() {
        match *marker {
            Marker::Press(i) => stroke.0 = Some((i, i)),
            Marker::Over(i) => {
                if let Some((start, _)) = stroke.0 {
                    stroke.0 = Some((start, i));
                }
            }
            Marker::Release => {
                let Some((a, b)) = stroke.0.take() else {
                    continue;
                };
                let words = words_between(text, a, b);
                let Some(first) = words.first() else {
                    continue;
                };
                let strings: Vec<String> = words.iter().map(|(s, e)| text[*s..*e].iter().collect()).collect();
                let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
                if ctrl {
                    for word in &strings {
                        vocab.extend_last(word, language);
                    }
                } else if let Some(word) = (words.len() == 1)
                    .then(|| {
                        let visible = vocab.visible(language);
                        marked_places(text, &visible).iter().find(|(s, _, _)| *s == first.0).map(|(_, _, index)| visible[*index].word.clone())
                    })
                    .flatten()
                {
                    // A click on a word marked, alone or with others: unmarked.
                    vocab.unmark(&word, language);
                } else {
                    vocab.toggle_words(&strings, false, language, &sentence_at(text, first.0));
                }
            }
        }
    }
}

/// The marks of a lesson kept at its end, forgotten when it is left before.
fn end_of_lesson(exercise: Res<Exercise>, mut vocab: ResMut<Vocab>, mut seen: Local<(u64, bool)>) {
    let ended = exercise.tutor.query == crate::klavaro::tutor::Query::End;
    if seen.0 != exercise.id {
        if !seen.1 {
            vocab.discard();
        }
        vocab.lesson.clear();
        *seen = (exercise.id, false);
    }
    if ended && !seen.1 {
        seen.1 = true;
        vocab.commit();
        // The words of a round typed: the next round takes the next ones.
        if exercise.mode == crate::progress::ExerciseMode::Words {
            let drilled = DRILLED.lock().map(|d| d.clone()).unwrap_or_default();
            let stamp = now();
            for word in vocab.words.iter_mut().filter(|w| drilled.contains(&w.word)) {
                word.last = stamp;
                word.plays += 1;
            }
            vocab.save();
        }
    }
}

/// The English of the marked words and of their sentences, from Google Translate when the
/// glossary does not have it, one at a time.
fn fill_translations(mut vocab: ResMut<Vocab>, mut translations: ResMut<crate::translate::Translations>) {
    if !crate::translate::AVAILABLE {
        return;
    }
    let missing = |w: &Word| w.english.is_none() || (w.sentence_english.is_none() && !w.sentence.is_empty());
    // The marks of the lesson first, then the words kept.
    let (kept, i) = match vocab.pending.iter().position(missing) {
        Some(i) => (false, i),
        None => match vocab.words.iter().position(missing) {
            Some(i) => (true, i),
            None => return,
        },
    };
    let vocab = vocab.bypass_change_detection();
    let word = if kept { &mut vocab.words[i] } else { &mut vocab.pending[i] };
    let mut done = false;
    if word.english.is_none() {
        match translations.english_of(&word.language, &word.to_translate()) {
            Some(Ok(english)) => {
                word.english = Some(english.to_lowercase().trim_end_matches('.').to_string());
                done = true;
            }
            // Failed: left without, tried again at the next start.
            Some(Err(())) => word.english = Some(String::new()),
            None => return,
        }
    }
    if word.sentence_english.is_none() {
        match translations.english_of(&word.language, &word.sentence) {
            Some(Ok(english)) => {
                word.sentence_english = Some(english);
                done = true;
            }
            Some(Err(())) => word.sentence_english = Some(String::new()),
            None => return,
        }
    }
    if done && kept {
        vocab.save();
    }
}

/// The color of the marker behind a character.
#[derive(Component)]
struct Highlight;

/// The marker behind the marked words of the text, and behind the stroke being drawn, while
/// the translation is shown.
fn highlight(
    exercise: Res<Exercise>,
    progress: Res<Progress>,
    vocab: Res<Vocab>,
    stroke: Res<Stroke>,
    view: Res<crate::prompt::PromptView>,
    highlights: Query<Entity, With<Highlight>>,
    mut drawn: Local<Option<(Option<Entity>, Option<(usize, usize)>, bool)>>,
    mut commands: Commands,
) {
    let language = marking_language(&progress);
    // Drawn again for a new text (its first line is a new node), a change of the marks, the
    // stroke moving, or the translation on or off.
    let key = (view.lines().first().map(|l| l.0), stroke.0, language.is_some());
    if *drawn == Some(key) && !vocab.is_changed() && !exercise.is_changed() {
        return;
    }
    *drawn = Some(key);
    for entity in &highlights {
        commands.entity(entity).try_despawn();
    }
    let Some(language) = language else {
        return;
    };
    let text = &exercise.tutor.text;
    let mut chars: Vec<usize> = marked_places(text, &vocab.visible(language)).iter().flat_map(|(s, e, _)| *s..*e).collect();
    if let Some((a, b)) = stroke.0 {
        chars.extend((a.min(b)..=a.max(b)).filter(|i| *i < text.len()));
    }
    chars.sort_unstable();
    chars.dedup();
    for i in chars {
        let Some(node) = view.char_entity(i) else {
            continue;
        };
        commands.spawn((
            Node { position_type: PositionType::Absolute, left: px(0), right: px(0), top: px(2), bottom: px(2), ..default() },
            bevy::feathers::theme::ThemeBackgroundColor(crate::theme::tokens::MARKER),
            // Behind the letter.
            ZIndex(-1),
            Pickable::IGNORE,
            Highlight,
            ChildOf(node),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    fn at(text: &[char], s: &str) -> usize {
        let string: String = text.iter().collect();
        string[..string.find(s).unwrap()].chars().count()
    }

    #[test]
    fn the_word_and_the_sentence_of_a_click() {
        let text = chars("Hij kwam. 'Zo'n mooie dag!' zei ze.¶\nDe kat.");
        let word = |i| word_at(&text, i).map(|(s, e)| text[s..e].iter().collect::<String>());
        assert_eq!(word(at(&text, "kwam") + 2).as_deref(), Some("kwam"));
        assert_eq!(word(at(&text, "Zo'n") + 3).as_deref(), Some("Zo'n"));
        assert_eq!(word(at(&text, " mooie")), None);
        assert_eq!(sentence_at(&text, at(&text, "mooie")), "'Zo'n mooie dag!'");
        assert_eq!(sentence_at(&text, at(&text, "zei")), "zei ze.");
        assert_eq!(sentence_at(&text, at(&text, "kat")), "De kat.");
    }

    #[test]
    fn a_click_again_unmarks() {
        let mut vocab = Vocab::default();
        assert!(vocab.toggle("Kwam", "nl", "Hij kwam."));
        assert_eq!(vocab.pending[0].word, "kwam");
        assert!(!vocab.toggle("kwam", "nl", "Hij kwam."));
        assert!(vocab.pending.is_empty());
    }

    #[test]
    fn the_marks_are_kept_at_the_end_of_the_lesson_only() {
        let mut vocab = Vocab::default();
        vocab.toggle("kwam", "nl", "");
        vocab.discard();
        assert!(vocab.words.is_empty() && vocab.pending.is_empty());
        vocab.toggle("kwam", "nl", "");
        vocab.toggle("kat", "nl", "");
        // As `commit`, without the file of the saves.
        vocab.words.append(&mut vocab.pending);
        assert_eq!(vocab.words.len(), 2);
        // A word kept, unmarked in a lesson: still there until its end, gone after.
        vocab.toggle("kat", "nl", "");
        assert_eq!(vocab.dropped, ["kat"]);
        assert_eq!(vocab.visible("nl").len(), 1);
        vocab.discard();
        assert_eq!(vocab.visible("nl").len(), 2);
    }

    #[test]
    fn words_together_and_apart() {
        let text = chars("Hij ging gisteren heen. Ze ging niet. Hij stelde de tsaar op de hoogte.");
        let mut vocab = Vocab::default();
        // A drag over "op de hoogte".
        let words = words_between(&text, at(&text, "op de"), at(&text, "hoogte") + 2);
        let strings: Vec<String> = words.iter().map(|(s, e)| text[*s..*e].iter().collect()).collect();
        vocab.toggle_words(&strings, false, "nl", "");
        assert_eq!(vocab.pending[0].word, "op de hoogte");
        // "ging", then Ctrl and "heen".
        vocab.toggle("ging", "nl", "");
        vocab.extend_last("heen", "nl");
        assert_eq!(vocab.pending[1].word, "ging … heen");
        assert_eq!(vocab.pending[1].to_translate(), "ging heen");
        let places = marked_places(&text, &vocab.visible("nl"));
        let marked: Vec<String> = places.iter().map(|(s, e, _)| text[*s..*e].iter().collect()).collect();
        // "ging" of "Ze ging niet." has no "heen" in its sentence.
        assert_eq!(marked, ["op", "de", "hoogte", "ging", "heen"]);
    }
}

/// A daily backup and an atomic write where there are files (`crate::saves`).
pub(crate) fn write_save(path: &std::path::Path, json: &str) -> std::io::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::saves::write(path, json);
    #[cfg(target_arch = "wasm32")]
    std::fs::write(path, json)
}
