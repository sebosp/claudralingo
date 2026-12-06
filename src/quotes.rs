//! The Quotes and the Affirmations exercises: famous quotes with their authors, positive
//! affirmations, see `data/quotes/LICENSES.md`.
use crate::klavaro::{draw_paragraph, rand_below};
use crate::language::Language;

#[cfg(test)]
const QUOTES: &str = include_str!("../data/quotes/quotes.txt");
const N_QUOTES: usize = 3;
const N_AFFIRMATIONS: usize = 6;

fn quotes(language: Language) -> Vec<String> {
    language
        .texts()
        .quotes
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(author, quote)| format!("{quote} - {author}"))
        .collect()
}

fn affirmations(language: Language) -> Vec<String> {
    language.texts().affirmations.lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect()
}

/// `count` different entries of `pool`, one per paragraph.
fn draw(mut pool: Vec<String>, count: usize) -> String {
    let mut text = String::new();
    for _ in 0..count.min(pool.len()) {
        draw_paragraph(&mut text, &pool.swap_remove(rand_below(pool.len())));
    }
    text
}

pub fn draw_quotes(language: Language) -> String {
    draw(quotes(language), N_QUOTES)
}

pub fn draw_affirmations(language: Language) -> String {
    draw(affirmations(language), N_AFFIRMATIONS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_only_use_the_keys_of_the_keyboards() {
        for language in Language::ALL {
            for entry in quotes(language).iter().chain(&affirmations(language)) {
                assert_eq!(entry.trim(), entry);
                for id in crate::layout::LayoutId::ALL {
                    let layout = id.build();
                    for c in entry.chars() {
                        assert!(layout.locate(c).is_some(), "{id:?} has no {c:?}: {entry}");
                    }
                }
            }
        }
        assert!(quotes(Language::English).len() >= 100);
        assert_eq!(QUOTES.lines().count(), quotes(Language::English).len());
        assert!(quotes(Language::Dutch).len() >= 50);
        assert!(affirmations(Language::Dutch).len() >= 50);
    }

    #[test]
    fn an_exercise_has_a_paragraph_per_entry() {
        for language in Language::ALL {
            assert_eq!(draw_quotes(language).lines().count(), N_QUOTES);
            assert_eq!(draw_affirmations(language).lines().count(), N_AFFIRMATIONS);
        }
    }
}
