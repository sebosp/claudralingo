//! The exercises around the basic course: the layer course, the lines of real words made of
//! the keys learned, and the warm-up on the keys that need it most.
use crate::klavaro::{KbdGrid, N_BASIC_LESSONS, UPSYM, basic::lesson_char_set, rand_below};
use crate::layout::{Layout, Row};
use crate::progress::LayoutProgress;

/// A lesson of the layer course: its name and its characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerLesson {
    pub name: String,
    pub chars: Vec<char>,
    /// The characters it adds to the lessons before it, about half of the drill: the others
    /// are the ones just learned, kept so that they stay. Empty for a review.
    pub new: Vec<char>,
    /// The new characters of the lesson before, reinforced: they come more than the older ones.
    pub recent: Vec<char>,
    /// The layer it teaches: a character typed on several layers is shown on this one, the
    /// `)` of a Raise lesson on Raise, not Lower. `None` for the lessons of all the layers.
    pub layer: Option<u8>,
    /// The row of the layer it is a step of, `"Lower: top row"`, or its review: the lessons of
    /// the course before version 1, see [`crate::progress::LAYER_COURSE`].
    pub part: String,
}

/// The lessons of the layer course. Each row of a layer comes a mirrored pair of keys at a time,
/// from the pinkies inward (pinkies, then ring fingers, middle fingers, index fingers, the inner
/// column of the index fingers), each lesson with the keys of the one before and with the row
/// learned just before it, the new pair about half of the time. Then each layer whole, then all
/// of them, as reviews. A keyboard without layers has its symbols instead, the shifted ones apart.
pub fn layer_lessons(layout: &Layout) -> Vec<LayerLesson> {
    const ROWS: [(Row, &str); 4] =
        [(Row::Home, "home row"), (Row::Top, "top row"), (Row::Bottom, "bottom row"), (Row::Number, "number row")];
    let mut lessons = Vec::new();
    let mut all = Vec::new();
    let push = |lessons: &mut Vec<LayerLesson>, name: String, chars: Vec<char>, new: Vec<char>, layer: Option<u8>, part: &str| {
        if chars.len() >= 2 {
            // The pair of the lesson before when it is a step of the same layer.
            let recent = match lessons.last() {
                Some(LayerLesson { new: before, layer: l, .. }) if !new.is_empty() && *l == layer => before.clone(),
                _ => Vec::new(),
            };
            lessons.push(LayerLesson { name, chars, new, recent, layer, part: part.to_string() });
        }
    };
    if layout.layer_names.len() > 1 {
        for layer in 1..layout.layer_names.len() {
            let name = layout.layer_names[layer];
            let mut whole = Vec::new();
            let mut previous_row: Vec<char> = Vec::new();
            let mut rows = 0;
            for (row, row_name) in ROWS {
                let part = format!("{name}: {row_name}");
                let groups = mirrored_groups(layout, layer, row);
                let row_chars: Vec<char> = groups.iter().flat_map(|(_, g)| g.iter().copied()).collect();
                if row_chars.len() < 2 {
                    continue;
                }
                rows += 1;
                let mut learned = previous_row.clone();
                for (i, (fingers, group)) in groups.iter().enumerate() {
                    for c in group {
                        if !learned.contains(c) {
                            learned.push(*c);
                        }
                    }
                    let title = if groups.len() == 1 {
                        part.clone()
                    } else if i == 0 {
                        format!("{name} {row_name}: {fingers}")
                    } else {
                        format!("{name} {row_name}: + {fingers}")
                    };
                    // The first pair of the first row of a layer is all new: drawn evenly.
                    let new = if learned.len() > group.len() { group.clone() } else { Vec::new() };
                    push(&mut lessons, title, learned.clone(), new, Some(layer as u8), &part);
                }
                for c in &row_chars {
                    if !whole.contains(c) {
                        whole.push(*c);
                    }
                }
                previous_row = row_chars;
            }
            all.extend(whole.iter().copied());
            // A review of the layer when it has more than one row of characters.
            if rows > 1 {
                let part = format!("{name}: all its keys");
                push(&mut lessons, part.clone(), whole, Vec::new(), Some(layer as u8), &part);
            }
        }
    } else {
        // The symbols of the base layer, then with Shift.
        for shifted in [false, true] {
            let chars: Vec<char> = layout
                .keys
                .iter()
                .filter_map(|k| k.outputs.first().copied().flatten())
                .map(|o| if shifted { o.up } else { o.lo })
                .filter(|c| !c.is_ascii_alphabetic() && !c.is_whitespace())
                .collect();
            all.extend(chars.iter().copied());
            let name = if shifted { "Symbols with Shift" } else { "Numbers and symbols" };
            push(&mut lessons, name.into(), chars, Vec::new(), None, name);
        }
    }
    let mut seen = Vec::new();
    all.retain(|c| {
        let new = !seen.contains(c);
        seen.push(*c);
        new
    });
    push(&mut lessons, "All the layers".into(), all, Vec::new(), None, "All the layers");
    lessons
}

/// The characters of a row of a layer by mirrored pairs of columns, from the outer columns
/// (the pinkies) inward, the left one first, with the name of their fingers. A column with one
/// character goes with the next one, a lesson adds two characters at least.
fn mirrored_groups(layout: &Layout, layer: usize, row: Row) -> Vec<(String, Vec<char>)> {
    // The columns of each hand, from the outside: by x, the left hand from the left.
    let column = |left: bool| {
        let mut keys: Vec<&crate::layout::KeySpec> =
            layout.keys.iter().filter(|k| k.row == row && k.left == left && k.finger != 5).collect();
        keys.sort_by(|a, b| if left { a.pos.x.total_cmp(&b.pos.x) } else { b.pos.x.total_cmp(&a.pos.x) });
        keys
    };
    let (left, right) = (column(true), column(false));
    let typed = |k: &crate::layout::KeySpec| {
        (!k.is_inherited(layer as u8)).then(|| k.outputs.get(layer).copied().flatten()).flatten().map(|o| o.lo).filter(|c| !c.is_whitespace())
    };
    let mut groups: Vec<(String, Vec<char>)> = Vec::new();
    let mut pending: Vec<char> = Vec::new();
    let mut pending_fingers: Vec<u8> = Vec::new();
    // A second column of the same finger, the inner one of the index.
    let mut inner = false;
    for i in 0..left.len().max(right.len()) {
        for side in [&left, &right] {
            if let Some(k) = side.get(i) {
                if let Some(c) = typed(k)
                    && !pending.contains(&c)
                    && !groups.iter().any(|(_, g)| g.contains(&c))
                {
                    pending.push(c);
                    pending_fingers.push(k.finger);
                    inner |= side[..i].iter().any(|o| o.finger == k.finger);
                }
            }
        }
        if pending.len() >= 2 {
            groups.push((fingers_name(&pending_fingers, inner), std::mem::take(&mut pending)));
            pending_fingers.clear();
            inner = false;
        }
    }
    // A last lonely character goes with the pair before it.
    if !pending.is_empty() {
        match groups.last_mut() {
            Some((_, last)) => last.extend(pending),
            None => groups.push((fingers_name(&pending_fingers, inner), pending)),
        }
    }
    groups
}

/// The fingers of a pair: "pinkies", "left pinky and index fingers", "index fingers, inner column".
fn fingers_name(fingers: &[u8], inner: bool) -> String {
    let mut kinds: Vec<u8> = fingers.iter().map(|f| if *f > 5 { 10 - f } else { *f }).collect();
    kinds.sort();
    kinds.dedup();
    let names: Vec<String> = kinds
        .iter()
        .map(|kind| {
            let (one, two) = match kind {
                1 => ("pinky", "pinkies"),
                2 => ("ring finger", "ring fingers"),
                3 => ("middle finger", "middle fingers"),
                _ => ("index", "index fingers"),
            };
            let (left, right) = (fingers.contains(kind), fingers.contains(&(10 - kind)));
            match (left, right) {
                (true, true) => two.to_string(),
                (true, false) => format!("left {one}"),
                _ => format!("right {one}"),
            }
        })
        .collect();
    let mut name = names.join(" and ");
    if inner {
        name.push_str(", inner column");
    }
    name
}

/// The characters of the basic lessons up to `lesson`, the ones learned so far.
pub fn learned_chars(grid: &KbdGrid, lesson: usize) -> Vec<char> {
    let mut chars: Vec<char> = Vec::new();
    for l in 1..=lesson.min(N_BASIC_LESSONS) {
        for c in lesson_char_set(l, grid) {
            if !chars.contains(&c) {
                chars.push(c);
            }
        }
    }
    chars
}

/// The common English words of SCOWL, by level, the most common first, see
/// `scripts/prepare_words.py`.
/// The words of the dictionary of the language typed with the characters learned only and with
/// a key of the lesson, with their weight: the common words and the words with more keys of the
/// lesson come up more often. A letter with an accent is typed as its plain letter; a word
/// repeated in the list (the Dutch one weighs its words so) counts once, heavier.
pub fn words_of(language: crate::language::Language, learned: &[char], lesson: &[char]) -> Vec<(&'static str, u32)> {
    use crate::language::base_letter;
    let mut weight = 1;
    let mut words: Vec<(&'static str, u32)> = Vec::new();
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for line in language.texts().dictionary.lines() {
        let line = line.trim();
        if let Some(level) = line.strip_prefix("= ") {
            weight = match level.trim() {
                "10" => 4,
                "20" => 2,
                _ => 1,
            };
        } else if !line.starts_with('#') && line.chars().count() >= 2 && line.chars().all(|c| learned.contains(&base_letter(c))) {
            let focus = line.chars().filter(|c| lesson.contains(&base_letter(*c))).count() as u32;
            if focus > 0 {
                match seen.get(line) {
                    Some(&i) => words[i].1 += weight * (1 + focus),
                    None => {
                        seen.insert(line, words.len());
                        words.push((line, weight * (1 + focus)));
                    }
                }
            }
        }
    }
    words
}

/// A few lines of real words made of the characters learned with the keys of the lesson, when
/// there are enough of them,
/// in the format of the basic lessons. A word does not come back before the ones drawn after
/// it, unless the keys make only a few words.
pub fn word_lines(language: crate::language::Language, learned: &[char], lesson: &[char], lines: usize) -> Option<String> {
    const MIN_WORDS: usize = 12;
    const LINE_LENGTH: usize = 50;
    let words = words_of(language, learned, lesson);
    if words.len() < MIN_WORDS {
        return None;
    }
    let total: u32 = words.iter().map(|(_, w)| w).sum();
    let memory = (words.len() / 2).min(40);
    let mut recent: Vec<usize> = Vec::new();
    let mut text = String::new();
    for _ in 0..lines {
        let mut line = String::new();
        while line.chars().count() < LINE_LENGTH {
            let mut pick = 0;
            for _ in 0..20 {
                pick = weighted(&words, rand_below(total as usize) as u32);
                if !recent.contains(&pick) {
                    break;
                }
            }
            recent.push(pick);
            if recent.len() > memory {
                recent.remove(0);
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(words[pick].0);
        }
        text.push_str(&line);
        text.push(UPSYM);
        text.push('\n');
    }
    Some(text)
}

/// The word at `r` of the weights laid end to end.
fn weighted(words: &[(&str, u32)], mut r: u32) -> usize {
    for (i, (_, w)) in words.iter().enumerate() {
        if r < *w {
            return i;
        }
        r -= w;
    }
    words.len() - 1
}

/// The keys to warm up on: the misses weigh more on the keys not practiced for a while, a
/// spaced repetition of the weak keys. The most needed first.
pub fn weak_keys(progress: &LayoutProgress, now: u64, n: usize) -> Vec<char> {
    const MIN_TOUCHES: u64 = 10;
    let mut keys: Vec<(char, f64)> = progress
        .keys
        .iter()
        .filter_map(|(k, s)| {
            let c = k.chars().next()?;
            let touches = s.hits + s.misses;
            if touches < MIN_TOUCHES || c == ' ' {
                return None;
            }
            let miss_rate = s.misses as f64 / touches as f64;
            let days = now.saturating_sub(s.last) as f64 / 86_400.0;
            // Forgotten slowly: a week without practice doubles the weight.
            Some((c, (miss_rate + 0.01) * (1.0 + days / 7.0)))
        })
        .collect();
    keys.sort_by(|a, b| b.1.total_cmp(&a.1));
    keys.into_iter().take(n).map(|(c, _)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::LayoutId;

    #[test]
    fn the_layer_course_of_the_corne() {
        let lessons = layer_lessons(&LayoutId::Corne36.build());
        let names: Vec<&str> = lessons.iter().map(|l| l.name.as_str()).collect();
        let at = |name: &str| &lessons[names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("{name} in {names:?}"))];
        let chars = |l: &LayerLesson| l.chars.iter().collect::<String>();
        // A mirrored pair at a time from the pinkies inward, with the pairs before.
        assert_eq!(chars(at("Raise home row: pinkies")), "-\\");
        let ring = at("Raise home row: + ring fingers");
        assert_eq!((chars(ring), ring.new.clone(), ring.recent.clone()), ("-\\=/".into(), vec!['=', '/'], vec![]));
        let middle = at("Raise home row: + middle fingers");
        assert_eq!((middle.new.clone(), middle.recent.clone()), (vec!['{', '}'], vec!['=', '/']));
        assert_eq!(chars(at("Raise home row: + index fingers, inner column")), "-\\=/{}[]()");
        // The whole Lower top row in the end, a new row with the row before it.
        let mut lower: Vec<char> = at("Lower top row: + index fingers, inner column").chars.clone();
        lower.sort();
        let mut row: Vec<char> = "!@#$%^&*()".chars().collect();
        row.sort();
        assert_eq!(lower, row);
        assert!(at("Raise top row: pinkies").chars.starts_with(&at("Raise home row: + index fingers, inner column").chars));
        assert_eq!(at("Raise bottom row: left pinky and index fingers").new, vec!['`', ',', '.']);
        assert_eq!(names.last(), Some(&"All the layers"));
        assert!(names.contains(&"Raise: all its keys"));
        // A keyboard without layers: its symbols.
        let qwerty = layer_lessons(&LayoutId::QwertyUs.build());
        assert!(qwerty.iter().any(|l| l.chars.contains(&'!')));
    }

    #[test]
    fn real_words_of_the_keys_learned() {
        let grid = KbdGrid::qwerty_us();
        // The home row: words as "salad", "flask".
        let learned = learned_chars(&grid, 10);
        assert!(words_of(crate::language::Language::English, &learned, &learned).iter().all(|(w, _)| w.chars().all(|c| learned.contains(&c))));
        let text = word_lines(crate::language::Language::English, &learned, &learned, 2).expect("enough words");
        assert_eq!(text.matches(UPSYM).count(), 2);
        // Two keys make no words.
        let first = learned_chars(&grid, 1);
        assert!(word_lines(crate::language::Language::English, &first, &first, 2).is_none());
        // The words of the top row lesson have one of its keys at least, with the home row.
        let (learned, lesson) = (learned_chars(&grid, 15), lesson_char_set(15, &grid));
        let words = words_of(crate::language::Language::English, &learned, &lesson);
        assert!(words.iter().all(|(w, _)| w.chars().any(|c| lesson.contains(&c))));
        assert!(words.iter().any(|(w, _)| *w == "fear"), "{words:?}");
    }

    #[test]
    fn the_home_row_makes_many_words() {
        let grid = KbdGrid::qwerty_us();
        let home: Vec<char> = "asdfghjkl".chars().collect();
        let words: Vec<&str> = words_of(crate::language::Language::English, &home, &home).into_iter().map(|(w, _)| w).collect();
        for w in ["ash", "gas", "fad", "flask", "salad", "glass", "half"] {
            assert!(words.contains(&w), "{w} in {words:?}");
        }
        assert!(words.len() > 60, "{}", words.len());
        // Two lines with no word twice.
        let text = word_lines(crate::language::Language::English, &home, &home, 2).unwrap();
        let drawn: Vec<&str> = text.split([' ', '\n', UPSYM]).filter(|w| !w.is_empty()).collect();
        let mut unique = drawn.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), drawn.len(), "{text}");
        // The words of each basic lesson, with --nocapture.
        for lesson in 1..=N_BASIC_LESSONS {
            let set = lesson_char_set(lesson, &grid);
            let n = words_of(crate::language::Language::English, &learned_chars(&grid, lesson), &set).len();
            println!("{lesson:2} {:>12} {n} words", set.iter().collect::<String>());
        }
    }

    #[test]
    fn weak_keys_first() {
        let mut progress = LayoutProgress::default();
        let now = 100 * 86_400;
        for (c, hits, misses, last) in [('a', 90, 10, now), ('b', 99, 1, now), ('c', 90, 10, now - 30 * 86_400)] {
            let s = progress.keys.entry(c.to_string()).or_default();
            s.hits = hits;
            s.misses = misses;
            s.last = last;
        }
        assert_eq!(weak_keys(&progress, now, 2), vec!['c', 'a']);
    }
}

#[cfg(test)]
mod dump {
    /// `cargo test --lib dump_courses -- --ignored --nocapture`: the sets of the courses.
    #[test]
    #[ignore]
    fn dump_courses() {
        let layout = crate::layout::LayoutId::Corne36.build();
        let grid = layout.klavaro_grid();
        for l in 1..=crate::klavaro::N_BASIC_LESSONS {
            let set: String = crate::klavaro::basic::lesson_char_set(l, &grid).iter().collect();
            let new: String = crate::klavaro::basic::new_chars(l, &grid).iter().collect();
            println!("basic {l:2} {set:30} new {new}");
        }
        for (i, l) in super::layer_lessons(&layout).iter().enumerate() {
            println!("layer {:2} {:40} {:24} new {:8} recent {}", i + 1, l.name, l.chars.iter().collect::<String>(), l.new.iter().collect::<String>(), l.recent.iter().collect::<String>());
        }
    }
}
