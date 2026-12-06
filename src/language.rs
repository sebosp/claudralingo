//! The language of the texts of the touch typing: the words, the paragraphs, the quotes and the
//! affirmations. A letter with an accent (ë, é, è, ï...) is also typed as its plain letter, the text
//! shows the real one.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    Dutch,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Dutch];

    /// The name of the language in itself, as the settings show it.
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Dutch => "Nederlands",
        }
    }

    /// The texts of the exercises in the language.
    pub fn texts(self) -> &'static Texts {
        match self {
            Language::English => &ENGLISH,
            Language::Dutch => &DUTCH,
        }
    }

    /// The code of the language, ISO 639-1.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Dutch => "nl",
        }
    }
}

/// The texts of a language, in the formats of the English ones.
pub struct Texts {
    /// One word a line, the common ones repeated, for the random words, see
    /// [`crate::klavaro::velocity`].
    pub words: &'static str,
    /// Paragraphs separated by empty lines, see [`crate::klavaro::fluidness`].
    pub paragraphs: &'static str,
    /// `author<tab>quote` lines, see [`crate::quotes`].
    pub quotes: &'static str,
    /// One affirmation a line.
    pub affirmations: &'static str,
    /// The words of the basic lessons, see [`crate::course::words_of`].
    pub dictionary: &'static str,
}

const ENGLISH: Texts = Texts {
    words: crate::klavaro::WORDS,
    // Written for claudralingo: animals, curious facts, short true stories, jokes, encouragement
    // (see `data/fluidness/README.md`). Klavaro's news articles of the 2000s were dull to type.
    paragraphs: include_str!("../data/fluidness/en.txt"),
    quotes: include_str!("../data/quotes/quotes.txt"),
    affirmations: include_str!("../data/quotes/affirmations.txt"),
    dictionary: include_str!("../data/scowl/english.txt"),
};

/// See `data/nl/LICENSES.md`. The common words repeated also make the dictionary of the lessons.
const DUTCH: Texts = Texts {
    words: include_str!("../data/nl/words.txt"),
    paragraphs: include_str!("../data/nl/paragraphs.txt"),
    quotes: include_str!("../data/nl/quotes.txt"),
    affirmations: include_str!("../data/nl/affirmations.txt"),
    dictionary: include_str!("../data/nl/words.txt"),
};

/// The letter without its accent, in its case: `e` for `ë`, `E` for `É`; the others unchanged.
pub fn base_letter(c: char) -> char {
    let lower = match c.to_lowercase().next().unwrap_or(c) {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        _ => return c,
    };
    if c.is_uppercase() { lower.to_ascii_uppercase() } else { lower }
}

/// The key typed is right for the character of the text: the same, or its plain letter.
pub fn accepts(typed: char, expected: char) -> bool {
    typed == expected || (expected != base_letter(expected) && typed == base_letter(expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plain_letter_is_typed_for_the_accented_one() {
        assert!(accepts('e', 'ë'));
        assert!(accepts('ë', 'ë'));
        assert!(accepts('E', 'É'));
        assert!(accepts('i', 'ï'));
        assert!(accepts('e', 'è'));
        assert!(accepts('c', 'ç'));
        // The case still counts, and the accent is not typed for the plain letter.
        assert!(!accepts('e', 'Ë'));
        assert!(!accepts('ë', 'e'));
        assert!(!accepts('a', 'e'));
        assert_eq!(base_letter('x'), 'x');
        assert_eq!(base_letter('¶'), '¶');
    }

    #[test]
    fn the_tutor_takes_the_plain_letters_and_keeps_the_real_ones() {
        use crate::klavaro::accuracy::Accuracy;
        use crate::klavaro::tutor::{CharState, Tutor};
        let mut tutor = Tutor::new("ideeën Één\u{b6}\n");
        let grid = crate::klavaro::KbdGrid::qwerty_us();
        let mut accur = Accuracy::default();
        for (i, c) in "ideeen Een".chars().enumerate() {
            tutor.process_touch(c, 0.2 * (i + 1) as f64, &mut accur, &grid);
        }
        assert!(tutor.states[..10].iter().all(|s| *s == CharState::Correct), "{:?}", tutor.states);
        assert_eq!(tutor.text[4], 'ë');
        // On a QWERTY the keys of the plain letters are shown for them.
        let layout = crate::layout::LayoutId::QwertyUs.build();
        assert_eq!(layout.locate('ë').map(|l| (l.key, l.shift)), layout.locate('e').map(|l| (l.key, l.shift)));
        assert_eq!(layout.locate('É').map(|l| l.shift), Some(true));
    }
}
