//! The Dutch dictionary of the marked words, offline: the base form of a word ("huizen" is the
//! plural of "huis", "ging" the past tense of "gaan") and its English meanings. From the Dutch
//! entries of the English Wiktionary, `data/nl/wiktionary.tsv`, built by
//! `scripts/prepare_wiktionary_nl.py` (CC BY-SA 4.0, see `data/nl/LICENSES.md`). The short
//! glosses of `data/nl/words_en.tsv`, chosen by hand for the common words, come first.
//!
//! Not in the web build: the table is 8 MB of text, and the browser keeps no words.
use std::collections::HashMap;
use std::sync::OnceLock;

/// A word looked up.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    /// The base form, as a dictionary lists it: "huis"; the word itself when it is one.
    pub lemma: String,
    /// What the word is of its base form: "plural", "past tense"; empty for the base form.
    pub form: String,
    /// The English meanings, the likeliest first: "a house, home; residence".
    pub meanings: Vec<String>,
    /// A compound the dictionary does not list, split in two: its meaning is the one of its
    /// parts ("zee (sea) + laars (boot)"), no English to type.
    pub compound: bool,
}

/// The lines of the table, by word: their parts of speech and meanings, and the base forms of
/// the inflected words.
struct Table {
    meanings: HashMap<&'static str, Vec<(&'static str, &'static str)>>,
    forms: HashMap<&'static str, Vec<(&'static str, &'static str)>>,
    /// The uses of a word in one of its meanings: the meaning, the Dutch, the English.
    examples: HashMap<&'static str, Vec<(&'static str, &'static str, &'static str)>>,
}

/// A meaning of a word and its uses in it, Dutch and English.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sense {
    pub meaning: String,
    pub examples: Vec<(String, String)>,
}

/// The words of the grammar: their own entry says more than the base form ("het" is "it", not an
/// inflection of "de").
const FUNCTION: [&str; 7] = ["pron", "det", "article", "prep", "conj", "particle", "num"];

#[cfg(not(target_arch = "wasm32"))]
const DATA: &str = include_str!("../data/nl/wiktionary.tsv");
#[cfg(target_arch = "wasm32")]
const DATA: &str = "";

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Table { meanings: HashMap::new(), forms: HashMap::new(), examples: HashMap::new() };
        for line in DATA.lines() {
            let mut fields = line.get(1..).unwrap_or_default().split('\t');
            let (Some(word), Some(a), Some(b)) = (fields.next(), fields.next(), fields.next()) else {
                continue;
            };
            match line.as_bytes()[0] {
                b'=' => table.meanings.entry(word).or_default().push((a, b)),
                b'>' => table.forms.entry(word).or_default().push((a, b)),
                b'~' => {
                    if let Some(english) = fields.next() {
                        table.examples.entry(word).or_default().push((a, b, english));
                    }
                }
                _ => {}
            }
        }
        table
    })
}

/// Loads the table in the background, so that the first word marked does not wait for it.
pub fn warm_up() {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(|| {
        table();
    });
}

/// The meanings of a base form, of all its parts of speech, at most `n`.
fn meanings_of(table: &Table, lemma: &str, n: usize) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for (_, meanings) in table.meanings.get(lemma).into_iter().flatten() {
        for meaning in meanings.split('|') {
            if !all.iter().any(|m| m == meaning) {
                all.push(meaning.to_string());
            }
        }
    }
    all.truncate(n);
    all
}

/// The meanings of a base form with their uses, at most `n` meanings, as [`Entry::meanings`]
/// lists them.
pub fn senses(lemma: &str, n: usize) -> Vec<Sense> {
    let table = table();
    let examples = table.examples.get(lemma).map(Vec::as_slice).unwrap_or_default();
    meanings_of(table, lemma, n)
        .into_iter()
        .map(|meaning| Sense {
            examples: examples.iter().filter(|(m, _, _)| *m == meaning).map(|(_, nl, en)| (nl.to_string(), en.to_string())).collect(),
            meaning,
        })
        .collect()
}

/// The hand-picked gloss of a common word and its base form: "kinderen" is ("children", "kind").
fn curated(word: &str) -> Option<(String, Option<String>)> {
    static GLOSSARY: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let glossary = GLOSSARY.get_or_init(|| include_str!("../data/nl/words_en.tsv").lines().filter_map(|line| line.split_once('\t')).collect());
    let gloss = glossary.get(word)?;
    match gloss.rsplit_once(" (") {
        Some((english, lemma)) => Some((english.to_string(), Some(lemma.trim_end_matches(')').to_string()))),
        None => Some((gloss.to_string(), None)),
    }
}

/// The base form and the meanings of a Dutch word, in small letters; `None` when the dictionary
/// does not know it.
pub fn look_up(word: &str) -> Option<Entry> {
    look_up_in(table(), word)
}

fn look_up_in(table: &Table, word: &str) -> Option<Entry> {
    known(table, word).or_else(|| separable(table, word)).or_else(|| compound(table, word))
}

/// The particles of the separable verbs: "op" of "opstellen", "neer" of "neerkijken".
const PARTICLES: [&str; 31] = [
    "aan", "af", "achter", "bij", "binnen", "buiten", "door", "heen", "in", "langs", "los", "mee", "na", "neer", "om", "onder", "op", "over",
    "rond", "samen", "tegen", "terug", "thuis", "toe", "uit", "vast", "voor", "voorbij", "weg", "dicht", "open",
];

/// A word of the table, or a form of one.
fn known(table: &Table, word: &str) -> Option<Entry> {
    known_with(table, word, true)
}

/// A word of the table, or a form of one; `hand_picked` puts the glosses of `words_en.tsv`
/// first, they read a common word as the verb ("wacht" is "wait (wachten)").
fn known_with(table: &Table, word: &str, hand_picked: bool) -> Option<Entry> {
    const SHOWN: usize = 3;
    let own = table.meanings.get(word);
    let grammar = own.is_some_and(|entries| entries.iter().any(|(pos, _)| FUNCTION.contains(pos)));
    // The stem of a verb is often a noun of its own ("stof", dust; "kots", vomit): the noun then.
    let noun = own.is_some_and(|entries| entries.iter().any(|(pos, _)| *pos != "verb"));
    let forms: Vec<(&str, &str)> = table
        .forms
        .get(word)
        .into_iter()
        .flatten()
        .copied()
        .filter(|(_, what)| !(noun && matches!(*what, "present tense" | "imperative")))
        // A word with meanings of its own is not read as another spelling ("rug", back).
        .filter(|(_, what)| !(own.is_some() && *what == "spelling"))
        .collect();
    let curated = curated(word).filter(|_| hand_picked);
    // The base form: the one of the hand-picked gloss, the first one of the table, none for a
    // word of the grammar or a base form itself.
    let (lemma, form) = match curated.as_ref().and_then(|(_, lemma)| lemma.clone()) {
        Some(lemma) => {
            let form = forms.iter().find(|(l, _)| *l == lemma).map_or("form", |(_, what)| what);
            (lemma, form.to_string())
        }
        None if grammar || curated.is_some() => (word.to_string(), String::new()),
        None => match forms.first() {
            Some((lemma, what)) => (lemma.to_string(), what.to_string()),
            None => (word.to_string(), String::new()),
        },
    };
    let mut meanings: Vec<String> = curated.map(|(english, _)| english).into_iter().collect();
    for meaning in meanings_of(table, &lemma, SHOWN) {
        if meanings.len() < SHOWN && !meanings.iter().any(|m| *m == meaning) {
            meanings.push(meaning);
        }
    }
    // A form that is also a word of its own ("huizen", to live): its meanings after.
    if lemma != word {
        for meaning in meanings_of(table, word, 1) {
            if !meanings.contains(&meaning) {
                meanings.push(meaning);
            }
        }
    }
    (!meanings.is_empty()).then_some(Entry { lemma, form, meanings, compound: false })
}

/// A form of a separable verb the table does not list: "rondgewandeld" is "rond" and
/// "gewandeld", the past participle of "rondwandelen".
fn separable(table: &Table, word: &str) -> Option<Entry> {
    PARTICLES.iter().filter_map(|p| word.strip_prefix(p).map(|rest| (*p, rest))).find_map(|(particle, rest)| {
        let verb = known(table, rest)?;
        let lemma = format!("{particle}{}", verb.lemma);
        table.meanings.contains_key(lemma.as_str()).then(|| Entry { meanings: meanings_of(table, &lemma, 3), lemma, form: verb.form, compound: false })
    })
}

/// A compound the table does not list: "zeelaarzen" is "zee" and "laarzen", the plural of
/// "laars", so "zeelaars", "zee (sea) + laars (boot)". The longest last word known wins; the
/// first word may end in a linking "s", "e" or "en" ("haviksneus", "erewacht"). Both are nouns,
/// adjectives or verbs, and the last one no conjugated verb: "kalfaten" is not "kalf" + "aten".
fn compound(table: &Table, word: &str) -> Option<Entry> {
    const PARTS: [&str; 4] = ["noun", "adj", "verb", "num"];
    const FINITE: [&str; 7] = ["present tense", "present plural", "past tense", "past plural", "imperative", "subjunctive", "form"];
    let content = |lemma: &str| table.meanings.get(lemma).is_some_and(|entries| entries.iter().any(|(pos, _)| PARTS.contains(pos)));
    let chars: Vec<(usize, char)> = word.char_indices().collect();
    (3..chars.len().saturating_sub(2)).find_map(|i| {
        let (head, tail) = word.split_at(chars[i].0);
        let last = known_with(table, tail, false).filter(|e| content(&e.lemma) && !FINITE.contains(&e.form.as_str()))?;
        let first = [head, head.strip_suffix('s').unwrap_or(""), head.strip_suffix('e').unwrap_or(""), head.strip_suffix("en").unwrap_or("")]
            .into_iter()
            .filter(|h| h.chars().count() >= 3)
            .find_map(|h| known_with(table, h, false).filter(|e| content(&e.lemma) && !FINITE.contains(&e.form.as_str())))
            // A word of its own, not a phrase it is a spelling of ("rug", not "rooie rug").
            .map(|e| if e.lemma.contains(' ') { Entry { lemma: head.to_string(), ..e } } else { e })?;
        let gloss = |e: &Entry| {
            let m = e.meanings.first().map_or("", |m| m.split([';', ',', '(']).next().unwrap_or(m).trim());
            ["a ", "an ", "the "].iter().find_map(|a| m.strip_prefix(a)).unwrap_or(m).to_string()
        };
        Some(Entry {
            meanings: vec![format!("{} ({}) + {} ({})", first.lemma, gloss(&first), last.lemma, gloss(&last))],
            lemma: format!("{head}{}", last.lemma),
            form: last.form,
            compound: true,
        })
    })
}

/// Words marked together: the phrase when the table has it ("in de omtrek"), otherwise the
/// separable verb they hold, its form the one of the verb: "ging … heen" is "heengaan", "keek op
/// hem neer" and "neer te zetten" are "neerkijken" and "neerzetten".
pub fn look_up_parts(parts: &[&str]) -> Option<Entry> {
    let table = table();
    match parts {
        [] => None,
        [one] => look_up_in(table, one),
        _ => {
            let phrase = parts.join(" ");
            if table.meanings.contains_key(phrase.as_str()) {
                return known(table, &phrase);
            }
            // The particle goes at the end of the clause: the last one first ("keek op hem neer"
            // is "neerkijken", not "opkijken").
            parts
                .iter()
                .rev()
                .filter(|p| PARTICLES.contains(p))
                .find_map(|particle| {
                    parts.iter().filter(|p| *p != particle).find_map(|verb| {
                        let base = known(table, verb)?;
                        let lemma = format!("{particle}{}", base.lemma);
                        table.meanings.contains_key(lemma.as_str()).then(|| Entry { meanings: meanings_of(table, &lemma, 3), lemma, form: base.form, compound: false })
                    })
                })
                .or_else(|| known(table, &phrase))
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_plural_is_looked_up_as_its_singular() {
        let entry = look_up("huizen").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("huis", "plural"));
        assert!(entry.meanings[0].contains("house"), "{entry:?}");
    }

    #[test]
    fn a_verb_form_is_looked_up_as_its_infinitive() {
        let entry = look_up("ging").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("gaan", "past tense"));
        let entry = look_up("gelopen").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("lopen", "past participle"));
    }

    #[test]
    fn the_hand_picked_gloss_comes_first() {
        // "kan" is "can (kunnen)", not "jug".
        let entry = look_up("kan").unwrap();
        assert_eq!(entry.lemma, "kunnen");
        assert_eq!(entry.meanings[0], "can");
    }

    #[test]
    fn a_word_of_the_grammar_keeps_its_own_meaning() {
        let entry = look_up("het").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("het", ""));
        assert!(entry.meanings[0].starts_with("it"), "{entry:?}");
    }

    #[test]
    fn a_base_form_is_itself() {
        let entry = look_up("huis").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("huis", ""));
        assert!(look_up("xqzzy").is_none());
    }

    #[test]
    fn the_meanings_have_their_uses() {
        let senses = senses("gaan", 3);
        assert_eq!(senses[0].meaning, "to go, to move from one place to another");
        assert_eq!(senses[0].examples[0], ("Ik ga naar het strand.".to_string(), "I'm going to the beach.".to_string()));
    }

    #[test]
    fn a_noun_is_not_read_as_the_stem_of_a_verb() {
        assert_eq!(look_up("stof").unwrap().lemma, "stof");
        assert_eq!(look_up("matrozen").unwrap().lemma, "matroos");
    }

    #[test]
    fn a_separable_participle_and_a_compound() {
        let entry = look_up("rondgewandeld").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("rondwandelen", "past participle"));
        let entry = look_up("zeelaarzen").unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("zeelaars", "plural"));
        assert!(entry.meanings[0].starts_with("zee (sea) + laars ("), "{entry:?}");
        assert_eq!(look_up("erewacht").unwrap().lemma, "erewacht");
        assert!(look_up("kalfaten").is_none_or(|e| e.lemma != "kalfeten"));
    }

    #[test]
    fn the_verb_of_a_phrase() {
        assert_eq!(look_up_parts(&["keek", "op", "hem", "neer"]).unwrap().lemma, "neerkijken");
        assert_eq!(look_up_parts(&["neer", "te", "zetten"]).unwrap().lemma, "neerzetten");
    }

    #[test]
    fn the_parts_of_a_separable_verb_make_it() {
        let entry = look_up_parts(&["ging", "heen"]).unwrap();
        assert_eq!((entry.lemma.as_str(), entry.form.as_str()), ("heengaan", "past tense"));
            }
}

/// Prints the words of a `words.json` as the dictionary sees them:
/// `CLAUDRALINGO_WORDS=~/.config/claudralingo/words.json cargo test --lib look_up_the_marked_words -- --ignored --nocapture`.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
#[ignore]
fn look_up_the_marked_words() {
    let path = std::env::var("CLAUDRALINGO_WORDS").expect("CLAUDRALINGO_WORDS");
    let vocab: crate::vocab::Vocab = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for word in &vocab.words {
        let mut looked = word.clone();
        looked.lemma.clear();
        looked.english = None;
        looked.look_up();
        println!("{:<24} {:<14} {:<16} {}", word.word, looked.lemma, looked.form, looked.meanings.join("; "));
    }
}
