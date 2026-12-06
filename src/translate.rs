//! The English of the Dutch texts while the keyboard is folded: the meanings of the random words
//! under them from a glossary in the app (`data/nl/words_en.tsv`); the paragraphs, books, quotes
//! and affirmations from Google Translate, under a rule halfway down, in the font of the text. A
//! batch of about [`BATCH_WORDS`] words at a time is fetched as the cursor reaches it and kept in
//! `translations.json` in the folder of the saves. Google answers sentence by sentence with the
//! original of each: a sentence typed turns its English green, near enough to follow along.
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};

use bevy::prelude::*;

use crate::game::Exercise;
use crate::klavaro::UPSYM;
use crate::progress::{ExerciseMode, Progress};

/// The platforms that reach Google Translate: not the browser (its rules keep the page from
/// calling it) nor the phones.
pub const AVAILABLE: bool = cfg!(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")));

/// The paragraphs of an exercise are translated together up to about this many words.
const BATCH_WORDS: usize = 150;

/// Under the text: the rule, then the lines of the translation.
#[derive(Component, Default, Clone)]
pub struct TranslationPane;

/// The lines of the translation, in the pane.
#[derive(Component, Default, Clone)]
pub struct TranslationText;

/// The room between the rule and the translation.
pub const RULE_GAP: f32 = 12.0;

/// A sentence of the translation: its English and the original Google read.
type Sentence = (String, String);

/// The translations fetched and the ones on their way, in [`STORE`]: the exercises of the books
/// in English, built outside the systems (`crate::game::generate`), read them too.
#[derive(Resource, Default)]
pub struct Translations;

struct Store {
    done: HashMap<String, Vec<Sentence>>,
    pending: HashSet<String>,
    failed: HashSet<String>,
    sender: Sender<(String, Result<Vec<Sentence>, String>)>,
    receiver: Receiver<(String, Result<Vec<Sentence>, String>)>,
}

static STORE: std::sync::LazyLock<Mutex<Store>> = std::sync::LazyLock::new(|| {
    let (sender, receiver) = channel();
    Mutex::new(Store { done: load(), pending: HashSet::new(), failed: HashSet::new(), sender, receiver })
});

fn store() -> std::sync::MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct TranslatePlugin;

impl Plugin for TranslatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Translations>()
            .add_systems(Update, (receive, swap_in_translation, show_translation).chain().after(crate::game::GameSystems));
    }
}

/// The language the text of the exercise is in, ISO 639-1, when it is to be translated.
fn source_language(progress: &Progress) -> Option<&'static str> {
    let code = match progress.mode {
        // A book in the language of its words, else the one it says (often wrong), else a text
        // file in the one of the settings.
        ExerciseMode::Book => {
            let books = &progress.books;
            let book = crate::books::open(books.folder.as_deref()?, books.current.as_deref()?).ok()?;
            // In English, typed in the language of the settings: the text is in that one.
            if let Some(to) = reverse_target(progress, &book) {
                return Some(to);
            }
            if let Some(language) = book_language(&book) {
                return (language != "en").then_some(language);
            }
            match book.language.as_deref() {
                Some(l) if l.to_lowercase().starts_with("nl") => "nl",
                Some(_) => return None,
                None => progress.language.code(),
            }
        }
        // The random words have their meanings under them, see `glosses_shown`; the drills of
        // the lessons are no words to translate.
        ExerciseMode::Velocity | ExerciseMode::Fluidness | ExerciseMode::Quotes | ExerciseMode::Affirmations => {
            progress.language.code()
        }
        _ => return None,
    };
    (code != "en").then_some(code)
}

/// The language of the words of a book, guessed once per book: the text is long.
fn book_language(book: &std::sync::Arc<crate::books::Book>) -> Option<&'static str> {
    static GUESSED: Mutex<Option<(usize, Option<&'static str>)>> = Mutex::new(None);
    let key = std::sync::Arc::as_ptr(book) as usize;
    let mut guessed = GUESSED.lock().unwrap_or_else(|e| e.into_inner());
    match *guessed {
        Some((k, language)) if k == key => language,
        _ => {
            let language = book.text_language();
            *guessed = Some((key, language));
            language
        }
    }
}

/// The language a book in English is typed in, its English under it: the one of the settings
/// when it is not English and the translations are on. The text says the language of the book,
/// else its `dc:language`.
pub fn reverse_target(progress: &Progress, book: &std::sync::Arc<crate::books::Book>) -> Option<&'static str> {
    let to = progress.language.code();
    if !AVAILABLE || !progress.translate || to == "en" {
        return None;
    }
    let english = match book_language(book) {
        Some(language) => language == "en",
        None => book.language.as_deref().is_some_and(|l| l.to_lowercase().starts_with("en")),
    };
    english.then_some(to)
}

/// A part of a book in English typed in another language, see [`reverse_target`].
#[derive(Debug, Clone, PartialEq)]
pub struct Reverse {
    /// The language typed, ISO 639-1.
    pub to: &'static str,
    /// The English of the part, its paragraphs a line each: what was sent to Google.
    pub english: String,
    /// The translation is the text of the exercise; else the English is, while it is on its way
    /// (or when it failed).
    pub ready: bool,
}

/// The paragraphs of an exercise a line each, without the paragraph signs.
fn plain_paragraphs(text: &str) -> String {
    text.split('\n').map(|p| p.replace(UPSYM, "").trim().to_string()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n")
}

/// The text of a book's part in English, typed in `to`: its translation, cleaned for the
/// keyboard, when it is there; else the English and the translation asked for. The translation
/// of `next`, the part after it, is asked for ahead.
pub fn reverse_part(to: &'static str, part: &str, next: Option<&str>, typeable: &impl Fn(char) -> bool) -> (String, Reverse) {
    let english = plain_paragraphs(part);
    if let Some(next) = next {
        let _ = get("en", to, &plain_paragraphs(next));
    }
    let translated = match get("en", to, &english) {
        Some(Ok(sentences)) => {
            let joined: String = sentences.iter().map(|(translation, _)| translation.as_str()).collect();
            let mut text = String::new();
            for paragraph in joined.split('\n') {
                let clean = crate::pasted::clean(paragraph, typeable);
                if !clean.is_empty() {
                    crate::klavaro::draw_paragraph(&mut text, &clean);
                }
            }
            (!text.is_empty()).then_some(text)
        }
        _ => None,
    };
    let ready = translated.is_some();
    (translated.unwrap_or_else(|| part.to_string()), Reverse { to, english, ready })
}

/// The translation of a part of a book arrived before a key was typed: the exercise is built
/// again with it.
fn swap_in_translation(exercise: Res<Exercise>, mut new_exercise: MessageWriter<crate::game::NewExercise>) {
    let Some(reverse) = exercise.reverse.as_ref().filter(|r| !r.ready) else {
        return;
    };
    if exercise.tutor.n_touchs == 0
        && exercise.tutor.query != crate::klavaro::tutor::Query::End
        && store().done.contains_key(&key("en", reverse.to, &reverse.english))
    {
        new_exercise.write_default();
    }
}

/// The translation shows: asked for, the keyboard folded, a text not in English.
pub fn wanted(progress: &Progress) -> Option<&'static str> {
    if !AVAILABLE || !progress.translate || !progress.keyboard_collapsed || progress.compact {
        return None;
    }
    source_language(progress)
}

/// The random words show their meaning under each of them, see [`crate::prompt`].
pub fn glosses_shown(progress: &Progress) -> bool {
    progress.mode == ExerciseMode::Velocity && wanted(progress) == Some("nl")
}

/// The meanings of the Dutch words, their first sense: "kwam" is "to come".
pub fn gloss(word: &str) -> Option<&'static str> {
    static GLOSSARY: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    let glossary = GLOSSARY.get_or_init(|| {
        include_str!("../data/nl/words_en.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(dutch, english)| {
                // "to come (komen)": the lemma left out, the first sense only, it fits under the word.
                let english = english.split(" (").next().unwrap_or(english);
                let english = english.split([',', ';']).next().unwrap_or(english).trim();
                (dutch.to_string(), english)
            })
            .collect()
    });
    glossary.get(&word.to_lowercase()).copied()
}

/// The paragraphs of the exercise in batches of whole paragraphs of about [`BATCH_WORDS`] words,
/// with the index of the char after each batch.
fn batches(text: &[char]) -> Vec<(String, usize)> {
    let mut batches: Vec<(String, usize)> = Vec::new();
    let (mut batch, mut words) = (String::new(), 0);
    let mut paragraph = String::new();
    for (i, c) in text.iter().enumerate() {
        match *c {
            UPSYM => {}
            '\n' => {
                let n = paragraph.split_whitespace().count();
                if words > 0 && words + n > BATCH_WORDS {
                    let end = batches.last().map_or(0, |b| b.1).max(i - paragraph.chars().count() - 1);
                    batches.push((std::mem::take(&mut batch), end));
                    words = 0;
                }
                if !batch.is_empty() {
                    batch.push('\n');
                }
                batch.push_str(paragraph.trim());
                words += n;
                paragraph.clear();
            }
            c => paragraph.push(c),
        }
    }
    if !batch.is_empty() {
        batches.push((batch, text.len()));
    }
    batches
}

fn receive() {
    let mut store = store();
    let results: Vec<_> = store.receiver.try_iter().collect();
    if results.is_empty() {
        return;
    }
    for (key, result) in results {
        store.pending.remove(&key);
        match result {
            Ok(english) => {
                store.done.insert(key, english);
            }
            Err(e) => {
                log::warn!("translation: {e}");
                store.failed.insert(key);
            }
        }
    }
    save(&store.done);
}

/// The key of a translation in the cache: the English ones as they always were.
fn key(from: &str, to: &str, text: &str) -> String {
    if to == "en" { format!("{from}:{text}") } else { format!("{from}>{to}:{text}") }
}

/// The translation of a text, its sentences with their originals, asked for when it is not there
/// yet: `None` while it is on its way.
fn get(from: &str, to: &str, text: &str) -> Option<Result<Vec<Sentence>, ()>> {
    let key = key(from, to, text);
    let mut store = store();
    if let Some(sentences) = store.done.get(&key) {
        return Some(Ok(sentences.clone()));
    }
    if store.failed.contains(&key) {
        return Some(Err(()));
    }
    if store.pending.insert(key.clone()) {
        let sender = store.sender.clone();
        let (from, to, text) = (from.to_string(), to.to_string(), text.to_string());
        std::thread::spawn(move || {
            let _ = sender.send((key, fetch(&from, &to, &text)));
        });
    }
    None
}

impl Translations {
    /// The English of a short text (a word, a sentence), asked for when it is not there yet:
    /// `None` while it is on its way.
    pub fn english_of(&mut self, from: &str, text: &str) -> Option<Result<String, ()>> {
        Some(match get(from, "en", text)? {
            Ok(sentences) => Ok(sentences.iter().map(|(english, _)| english.trim()).collect::<Vec<_>>().join(" ")),
            Err(()) => Err(()),
        })
    }

}

/// The chars of the batch's English, each with whether its sentence is typed: a sentence is
/// typed once as many letters (not the spaces) were typed as its original has, counted from the
/// start of the batch.
fn marked(sentences: &[Sentence], typed: usize) -> Vec<(char, bool)> {
    let mut count = 0;
    let mut chars = Vec::new();
    for (english, original) in sentences {
        count += original.chars().filter(|c| !c.is_whitespace()).count();
        let done = typed >= count;
        chars.extend(english.chars().map(|c| (c, done)));
    }
    chars
}

/// The lines shown, as runs of chars typed or not: those around the first sentence not typed
/// yet, two lines before it at most, as many as `rows`.
fn shown_lines(chars: &[(char, bool)], columns: usize, rows: usize) -> Vec<Vec<(String, bool)>> {
    let text: Vec<char> = chars.iter().map(|(c, _)| *c).collect();
    let lines = crate::prompt::wrap(&text, columns);
    let next = chars.iter().position(|(_, done)| !done).unwrap_or(chars.len());
    let current = lines.iter().position(|(_, end)| next < *end).unwrap_or(lines.len().saturating_sub(1));
    let first = current.saturating_sub(2).min(lines.len().saturating_sub(rows));
    lines[first..(first + rows).min(lines.len())]
        .iter()
        .map(|(start, end)| {
            let mut runs: Vec<(String, bool)> = Vec::new();
            for (c, done) in &chars[*start..*end] {
                match runs.last_mut() {
                    Some((run, d)) if d == done => run.push(*c),
                    _ => runs.push((c.to_string(), *done)),
                }
            }
            runs
        })
        .collect()
}

/// The words marked in the lesson just ended, as dictionary entries: the word and its base form
/// ("huizen → huis"), then its meanings ("(plural) a house, home; residence").
fn lesson_marks(vocab: &crate::vocab::Vocab) -> Vec<(String, String)> {
    vocab
        .lesson
        .iter()
        .map(|marked| {
            let word = vocab.words.iter().find(|w| w.word == *marked);
            let head = match word {
                Some(w) if w.base() != w.word => format!("{} → {}", w.word, w.base()),
                _ => marked.clone(),
            };
            let english = match word {
                Some(w) if !w.meanings.is_empty() => w.meanings.join("; "),
                Some(w) => match w.english.as_deref() {
                    None => "…".to_string(),
                    Some("") => "(no translation)".to_string(),
                    Some(e) => e.to_string(),
                },
                None => "…".to_string(),
            };
            let meaning = match word {
                Some(w) if w.base() != w.word && !w.form.is_empty() => format!("({}) {english}", w.form),
                _ => english,
            };
            (head, meaning)
        })
        .collect()
}

/// A text cut in lines of `columns` at most, at the spaces, the lines after the first indented
/// as it is.
fn wrap(text: &str, indent: usize, columns: usize) -> Vec<String> {
    let pad = " ".repeat(indent);
    let width = columns.saturating_sub(indent).max(10);
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(format!("{pad}{line}"));
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(format!("{pad}{line}"));
    }
    lines
}

/// "Type your words": the card of the word of the line of the cursor.
fn word_card(exercise: &Exercise, vocab: &crate::vocab::Vocab, uses: &mut crate::usage::Uses, columns: usize, rows: usize) -> Vec<Vec<(String, bool)>> {
    let cursor = exercise.tutor.cursor.min(exercise.tutor.text.len());
    let line = exercise.tutor.text[..cursor].iter().filter(|c| **c == '\n').count();
    let drilled = crate::vocab::DRILLED.lock().map(|d| d.get(line).cloned()).ok().flatten();
    let Some(word) = drilled.and_then(|d| vocab.words.iter().find(|w| w.word == d)) else {
        return Vec::new();
    };
    let mut lines = card_of(word, uses, columns, 3);
    lines.truncate(rows);
    lines.into_iter().map(|run| vec![run]).collect()
}

/// The dictionary entry of a marked word: the word and its base form, its meanings numbered (at
/// most `senses`) and under each its uses with their English (the dictionary's, else Tatoeba's),
/// the Dutch `true`.
fn card_of(word: &crate::vocab::Word, uses: &mut crate::usage::Uses, columns: usize, senses_shown: usize) -> Vec<(String, bool)> {
    let base = word.base();
    let mut lines: Vec<(String, bool)> = Vec::new();
    let head = match (base != word.word, word.form.is_empty()) {
        (true, false) => format!("{} → {}, {}", word.word, base, word.form),
        (true, true) => format!("{} → {}", word.word, base),
        _ => base.to_string(),
    };
    lines.push((head, true));
    let mut senses = crate::dictionary::senses(base, senses_shown);
    if senses.is_empty() {
        senses = word.meanings.iter().map(|m| crate::dictionary::Sense { meaning: m.clone(), examples: Vec::new() }).collect();
    }
    if senses.is_empty()
        && let Some(english) = word.english.as_deref().filter(|e| !e.is_empty())
    {
        senses.push(crate::dictionary::Sense { meaning: english.to_string(), examples: Vec::new() });
    }
    for (i, sense) in senses.iter().enumerate() {
        for (j, l) in wrap(&sense.meaning, 3, columns).into_iter().enumerate() {
            let l = if j == 0 { format!("{:<3}{}", i + 1, l.trim_start()) } else { l };
            lines.push((l, false));
        }
        for (dutch, english) in &sense.examples {
            lines.extend(wrap(dutch, 6, columns).into_iter().map(|l| (l, true)));
            lines.extend(wrap(english, 6, columns).into_iter().map(|l| (l, false)));
        }
    }
    // No use in the dictionary: Tatoeba's, of the base form, else of the word marked.
    if senses.iter().all(|s| s.examples.is_empty()) {
        let found = match uses.of(base).map(<[_]>::to_vec) {
            Some(found) if found.is_empty() && base != word.word => uses.of(&word.word).map(<[_]>::to_vec),
            found => found,
        };
        match found {
            Some(found) if !found.is_empty() => {
                lines.push(("Uses, from Tatoeba:".to_string(), false));
                for (dutch, english) in found {
                    lines.extend(wrap(&dutch, 6, columns).into_iter().map(|l| (l, true)));
                    lines.extend(wrap(&english, 6, columns).into_iter().map(|l| (l, false)));
                }
            }
            None if AVAILABLE => lines.push(("Looking for uses…".to_string(), false)),
            _ => {}
        }
    }
    lines
}

/// "Your sentences": the English of the sentence, then under a rule the dictionary entries of
/// the words marked in it, one meaning each when there are several words.
fn sentence_view(vocab: &crate::vocab::Vocab, uses: &mut crate::usage::Uses, translations: &mut Translations, columns: usize, rows: usize) -> Vec<Vec<(String, bool)>> {
    let Some((sentence, marked)) = crate::vocab::SENTENCE.lock().ok().and_then(|s| s.clone()) else {
        return Vec::new();
    };
    let words: Vec<&crate::vocab::Word> = marked.iter().filter_map(|m| vocab.words.iter().find(|w| w.word == *m)).collect();
    let stored = words.iter().find_map(|w| w.sentence_english.clone().filter(|e| !e.is_empty()));
    let language = words.first().map_or("nl", |w| w.language.as_str());
    let english = match stored {
        Some(english) => english,
        None => match translations.english_of(language, &sentence) {
            Some(Ok(english)) => english,
            Some(Err(())) => "The translation could not be fetched.".to_string(),
            None => "Translating...".to_string(),
        },
    };
    let mut lines: Vec<(String, bool)> = wrap(&english, 0, columns).into_iter().map(|l| (l, true)).collect();
    // The third part: as a rule, then the entries.
    lines.push((String::new(), false));
    lines.push(("─".repeat(columns), false));
    let senses = if words.len() > 1 { 1 } else { 3 };
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            lines.push((String::new(), false));
        }
        lines.extend(card_of(word, uses, columns, senses));
    }
    lines.truncate(rows);
    lines.into_iter().map(|run| vec![run]).collect()
}

/// The translation of the batch of the cursor under the rule, the sentences typed green; the next
/// batch asked for ahead. The text above keeps the half of the room, see `crate::ui`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_translation(
    progress: Res<Progress>,
    exercise: Res<Exercise>,
    room: Res<crate::prompt::TextRoom>,
    asset_server: Res<AssetServer>,
    mut translations: ResMut<Translations>,
    vocab: Res<crate::vocab::Vocab>,
    mut uses: ResMut<crate::usage::Uses>,
    mut panes: Query<&mut Node, (With<TranslationPane>, Without<crate::ui::PromptRoot>)>,
    mut prompts: Query<&mut Node, (With<crate::ui::PromptRoot>, Without<TranslationPane>)>,
    roots: Query<Entity, With<TranslationText>>,
    mut shown: Local<Option<Shown>>,
    mut scroll: Local<usize>,
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
) {
    let (Ok(mut pane), Ok(mut prompt), Ok(root)) = (panes.single_mut(), prompts.single_mut(), roots.single()) else {
        return;
    };
    let metrics = crate::prompt::metrics(&progress);
    let rows = ((room.0 / metrics.line_height).floor() as usize).max(1);
    let from = wanted(&progress).filter(|_| !glosses_shown(&progress) && exercise.mode.is_typing());
    // At the end of the lesson, under its results: the words marked in it with their English,
    // nothing when none was marked.
    let ended = exercise.tutor.query == crate::klavaro::tutor::Query::End;
    let entries = if ended && from.is_some() { lesson_marks(&vocab) } else { Vec::new() };
    // PgUp PgDn scroll them by a page when they do not fit (no hint: they rarely overflow).
    let page = ((room.0 / ENTRY_HEIGHT).floor() as usize).saturating_sub(1).max(1);
    if !ended {
        *scroll = 0;
    } else if keys.just_pressed(KeyCode::PageDown) {
        *scroll += page;
    } else if keys.just_pressed(KeyCode::PageUp) {
        *scroll = scroll.saturating_sub(page);
    }
    *scroll = (*scroll).min(entries.len().saturating_sub(1));
    let marks = (!entries.is_empty()).then(Vec::new);
    let card = match (exercise.mode, progress.mode == exercise.mode && !ended) {
        (ExerciseMode::Words, true) => Some(word_card(&exercise, &vocab, &mut uses, metrics.columns, rows)),
        (ExerciseMode::Sentences, true) => Some(sentence_view(&vocab, &mut uses, &mut translations, metrics.columns, rows)),
        _ => None,
    }
    .filter(|lines| !lines.is_empty());
    let words = card.is_some() && !ended;
    // A book in English typed in another language: its English, the sentences typed green.
    let reverse = exercise.reverse.as_ref().filter(|_| from.is_some() && exercise.mode == ExerciseMode::Book).map(|reverse| {
        if !reverse.ready {
            return Vec::new();
        }
        let typed = exercise.tutor.text[..exercise.tutor.cursor.min(exercise.tutor.text.len())]
            .iter()
            .filter(|c| !c.is_whitespace() && **c != UPSYM)
            .count();
        match get("en", reverse.to, &reverse.english) {
            // Google's sentences are (translation, English): the English shown, the translation typed.
            Some(Ok(sentences)) => {
                let swapped: Vec<Sentence> = sentences.into_iter().map(|(translation, english)| (english, translation)).collect();
                shown_lines(&marked(&swapped, typed), metrics.columns, rows)
            }
            _ => Vec::new(),
        }
    });
    let lines = if ended { marks } else if card.is_some() { card } else if reverse.is_some() { reverse.filter(|l| !l.is_empty()) } else { from.map(|from| {
        let all = batches(&exercise.tutor.text);
        let cursor = exercise.tutor.cursor;
        let i = all.iter().position(|(_, end)| cursor < *end).unwrap_or(all.len().saturating_sub(1));
        let start = if i == 0 { 0 } else { all[i - 1].1 };
        let lines = match all.get(i) {
            Some((batch, end)) => {
                let typed = exercise.tutor.text[start.min(*end)..cursor.clamp(start, *end)]
                    .iter()
                    .filter(|c| !c.is_whitespace() && **c != UPSYM)
                    .count();
                match get(from, "en", batch) {
                    Some(Ok(sentences)) => shown_lines(&marked(&sentences, typed), metrics.columns, rows),
                    Some(Err(())) => vec![vec![("The translation could not be fetched.".to_string(), false)]],
                    None => vec![vec![("Translating...".to_string(), false)]],
                }
            }
            None => Vec::new(),
        };
        // The next batch, ready when the cursor gets there.
        if let Some((next, _)) = all.get(i + 1) {
            let _ = get(from, "en", next);
        }
        lines
    }) };
    // The text keeps the upper half, the rule halfway down, the translation the lower half.
    let on = lines.is_some();
    let display = if on { Display::Flex } else { Display::None };
    if pane.display != display {
        pane.display = display;
    }
    let (width, min_height) = if on { (px(crate::prompt::TEXT_WIDTH), px(room.0)) } else { (Val::Auto, Val::Auto) };
    if prompt.width != width || prompt.min_height != min_height {
        prompt.width = width;
        prompt.min_height = min_height;
    }
    let lines = lines.unwrap_or_default();
    // The same lines in another color: drawn again.
    let lines_key = (lines, words, entries, *scroll);
    if shown.as_ref() == Some(&lines_key) {
        return;
    }
    let (lines, words, entries, first) = lines_key.clone();
    commands.entity(root).despawn_children();
    if !entries.is_empty() {
        spawn_entries(&mut commands, root, &asset_server, &entries, first);
        *shown = Some(lines_key);
        return;
    }
    let font = TextFont {
        font: bevy::text::FontSource::Handle(asset_server.load(bevy::feathers::constants::fonts::MONO)),
        font_size: FontSize::Px(metrics.font_size),
        ..default()
    };
    for runs in &lines {
        let line = commands
            .spawn((Node { flex_direction: FlexDirection::Row, height: px(metrics.line_height), align_items: AlignItems::Center, ..default() }, ChildOf(root)))
            .id();
        // Each run as wide as its chars in the text above: the columns line up.
        for (run, done) in runs {
            commands.spawn((
                Text::new(run.clone()),
                font.clone(),
                bevy::text::LetterSpacing::Px(metrics.letter_spacing),
                TextLayout { linebreak: LineBreak::NoWrap, ..default() },
                bevy::feathers::theme::ThemedText,
                // The card of a word: the Dutch in the color of the text, its English dimmed; green
                // is for what was typed.
                bevy::feathers::theme::ThemeTextColor(match (*done, words) {
                    (true, true) => bevy::feathers::tokens::TEXT_MAIN,
                    (true, false) => crate::theme::tokens::CHAR_CORRECT,
                    (false, _) => crate::theme::tokens::CHAR_PENDING,
                }),
                Node { width: px(run.chars().count() as f32 * metrics.char_width), flex_shrink: 0.0, ..default() },
                ChildOf(line),
            ));
        }
    }
    *shown = Some(lines_key);
}

/// What the pane shows: its lines and whether they are a word card, or the entries of the words
/// marked in the lesson just ended and the first one shown.
type Shown = (Vec<Vec<(String, bool)>>, bool, Vec<(String, String)>, usize);

/// About the height of an entry of the words marked: the word, a line of meaning, the gap.
const ENTRY_HEIGHT: f32 = 52.0;

/// The words marked in the lesson just ended, from the `first`, as in a dictionary, in the size
/// of the rest of the interface: the number, then the word in bold and under it its meaning,
/// wrapped under the word.
fn spawn_entries(commands: &mut Commands, root: Entity, asset_server: &AssetServer, entries: &[(String, String)], first: usize) {
    let font = |path| TextFont { font: bevy::text::FontSource::Handle(asset_server.load(path)), font_size: FontSize::Px(16.0), ..default() };
    let regular = font(bevy::feathers::constants::fonts::REGULAR);
    let bold = font(bevy::feathers::constants::fonts::BOLD);
    for (i, (head, meaning)) in entries.iter().enumerate().skip(first) {
        let entry = commands
            .spawn((Node { flex_direction: FlexDirection::Row, width: percent(100), margin: UiRect::bottom(px(8)), ..default() }, ChildOf(root)))
            .id();
        commands.spawn((
            Text::new(format!("{}.", i + 1)),
            regular.clone(),
            TextLayout { justify: Justify::Right, linebreak: LineBreak::NoWrap },
            bevy::feathers::theme::ThemedText,
            bevy::feathers::theme::ThemeTextColor(crate::theme::tokens::CHAR_PENDING),
            Node { width: px(32), margin: UiRect::right(px(10)), flex_shrink: 0.0, ..default() },
            ChildOf(entry),
        ));
        let body = commands
            .spawn((Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, min_width: px(0), row_gap: px(2), ..default() }, ChildOf(entry)))
            .id();
        commands.spawn((
            Text::new(head.clone()),
            bold.clone(),
            bevy::feathers::theme::ThemedText,
            bevy::feathers::theme::ThemeTextColor(bevy::feathers::tokens::TEXT_MAIN),
            ChildOf(body),
        ));
        commands.spawn((
            Text::new(meaning.clone()),
            regular.clone(),
            bevy::feathers::theme::ThemedText,
            bevy::feathers::theme::ThemeTextColor(crate::theme::tokens::CHAR_PENDING),
            Node { max_width: percent(100), ..default() },
            ChildOf(body),
        ));
    }
}

/// The free endpoint of Google Translate, the one of its web page.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn fetch(from: &str, to: &str, text: &str) -> Result<Vec<Sentence>, String> {
    let mut response = ureq::get("https://translate.googleapis.com/translate_a/single")
        .query("client", "gtx")
        .query("sl", from)
        .query("tl", to)
        .query("dt", "t")
        .query("q", text)
        .call()
        .map_err(|e| e.to_string())?;
    let body = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
    parse(&body)
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn fetch(_from: &str, _to: &str, _text: &str) -> Result<Vec<Sentence>, String> {
    Err("no translation on this platform".into())
}

/// `[[["The translation. ","De vertaling. ",...],...],...]`: the English and the original of each
/// sentence.
#[cfg_attr(any(target_arch = "wasm32", target_os = "android", target_os = "ios"), allow(dead_code))]
fn parse(body: &str) -> Result<Vec<Sentence>, String> {
    let json: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let sentences = json.get(0).and_then(|s| s.as_array()).ok_or("no sentences in the answer")?;
    Ok(sentences
        .iter()
        .filter_map(|s| Some((s.get(0)?.as_str()?.to_string(), s.get(1)?.as_str()?.to_string())))
        .collect())
}

fn cache_path() -> Option<std::path::PathBuf> {
    // `translations.json` held the English alone, without the sentences.
    #[cfg(not(target_arch = "wasm32"))]
    return crate::progress::config_dir().map(|dir| dir.join("sentences.json"));
    #[cfg(target_arch = "wasm32")]
    None
}

fn load() -> HashMap<String, Vec<Sentence>> {
    #[cfg(not(target_arch = "wasm32"))]
    return cache_path().and_then(|path| crate::saves::load(&path)).unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    HashMap::new()
}

fn save(done: &HashMap<String, Vec<Sentence>>) {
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
    fn the_answer_of_google_translate() {
        let body = r#"[[["The little one. ","De kleine. ",null,null,10],["He came.","Hij kwam.",null,null,10]],null,"nl"]"#;
        let sentences = parse(body).unwrap();
        assert_eq!(sentences.len(), 2);
        assert_eq!(sentences[1], ("He came.".to_string(), "Hij kwam.".to_string()));
        assert!(parse("<html>").is_err());
    }

    #[test]
    fn a_sentence_typed_turns_its_english_green() {
        let sentences = vec![("The little one. ".to_string(), "De kleine. ".to_string()), ("He came.".to_string(), "Hij kwam.".to_string())];
        // "De kleine." has 9 letters and signs, the space not counted.
        let done = |typed| marked(&sentences, typed).iter().filter(|(_, d)| *d).count();
        assert_eq!(done(8), 0);
        assert_eq!(done(9), "The little one. ".chars().count());
        assert_eq!(done(17), marked(&sentences, 17).len());
        // The lines around the sentence being typed, as runs typed or not.
        let lines = shown_lines(&marked(&sentences, 9), 12, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines[0][0].1);
    }

    #[test]
    fn a_book_in_english_is_typed_in_dutch() {
        let part = format!("The little one.{UPSYM}\nHe came.{UPSYM}\n");
        let english = plain_paragraphs(&part);
        assert_eq!(english, "The little one.\nHe came.");
        let typeable = |c: char| c.is_ascii_graphic();
        // Not fetched yet: the English is typed meanwhile.
        store().pending.insert(key("en", "nl", &english));
        let (text, reverse) = reverse_part("nl", &part, None, &typeable);
        assert_eq!((text.as_str(), reverse.ready), (part.as_str(), false));
        // Google's sentences, the translation first, a paragraph each.
        let sentences = vec![("De kleine.\n".to_string(), "The little one.\n".to_string()), ("Hij kwam.".to_string(), "He came.".to_string())];
        store().done.insert(key("en", "nl", &english), sentences);
        let (text, reverse) = reverse_part("nl", &part, None, &typeable);
        assert_eq!(text, format!("De kleine.{UPSYM}\nHij kwam.{UPSYM}\n"));
        assert!(reverse.ready);
    }

    #[test]
    fn the_words_have_a_short_meaning() {
        assert_eq!(gloss("kwam"), Some("to come"));
        assert_eq!(gloss("Aan"), Some("at"));
        assert_eq!(gloss("xyzzy"), None);
    }

    #[test]
    fn the_paragraphs_go_in_batches_of_whole_paragraphs() {
        let paragraph = |n: usize| format!("{}{UPSYM}\n", vec!["woord"; n].join(" "));
        let text: Vec<char> = format!("{}{}{}", paragraph(100), paragraph(40), paragraph(80)).chars().collect();
        let all = batches(&text);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].0.split('\n').count(), 2);
        assert_eq!(all[1].0.split_whitespace().count(), 80);
        // The first batch ends after its second paragraph, the last one at the end of the text.
        let first_end = paragraph(100).chars().count() + paragraph(40).chars().count();
        assert_eq!(all[0].1, first_end);
        assert_eq!(all[1].1, text.len());
    }
}
