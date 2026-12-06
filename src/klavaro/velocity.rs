//! The velocity exercises, `velocity.c` of Klavaro: random words of the dictionary.
use super::{draw_paragraph, rand_below, to_upper};

pub const GOAL_ACCURACY: f64 = 95.0;
pub const GOAL_SPEED: f64 = 50.0;

/// `velo_draw_random_words`: 4 paragraphs of 20 words, the first one capitalized. The word list
/// repeats the common words to weight them ("the" 83 times), a word is drawn again when it is
/// the one before it, so that "the the" never comes up.
pub fn draw_random_words(language: crate::language::Language) -> String {
    let dict = real_words(language);
    let mut text = String::new();
    let mut previous = "";
    for _ in 0..4 {
        let mut words: Vec<String> = Vec::with_capacity(20);
        while words.len() < 20 {
            let word = dict[rand_below(dict.len())];
            if word.eq_ignore_ascii_case(previous) {
                continue;
            }
            previous = word;
            words.push(word.to_string());
        }
        if let Some(first) = words.first_mut() {
            let mut chars = first.chars();
            if let Some(c) = chars.next() {
                *first = to_upper(c).to_string() + chars.as_str();
            }
        }
        let paragraph = words.join(" ") + ".";
        draw_paragraph(&mut text, &paragraph);
    }
    text
}

/// The words of the list that are in the dictionary of the language: Klavaro's English list is
/// every word of its paragraphs, split at the apostrophes ("we've" gave "ve", "isn't" "isn"), with
/// the abbreviations and the names ("Mr", "Mt", "BBC", "London"); those are left out.
fn real_words(language: crate::language::Language) -> Vec<&'static str> {
    let texts = language.texts();
    let known: std::collections::HashSet<String> = texts
        .dictionary
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty() && !w.starts_with('#') && !w.starts_with('='))
        .map(str::to_lowercase)
        .collect();
    texts.words.lines().map(str::trim).filter(|w| !w.is_empty() && known.contains(&w.to_lowercase())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_words() {
        for language in crate::language::Language::ALL {
            let words = real_words(language);
            assert!(words.len() > 1000, "{language:?}: {}", words.len());
            for fragment in ["ve", "th", "isn", "Mr", "Mt", "Dr", "BBC"] {
                assert!(!words.contains(&fragment), "{language:?}: {fragment}");
            }
        }
        assert!(real_words(crate::language::Language::English).contains(&"the"));
    }

    #[test]
    fn no_word_twice_in_a_row() {
        for _ in 0..200 {
            let text = draw_random_words(crate::language::Language::English).to_lowercase();
            let words: Vec<&str> =
                text.split(|c: char| c.is_whitespace() || c == '.' || c == crate::klavaro::UPSYM).filter(|w| !w.is_empty()).collect();
            for pair in words.windows(2) {
                assert_ne!(pair[0], pair[1], "{text}");
            }
        }
    }
}
