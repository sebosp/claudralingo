//! The finger drills: the keys of one finger only, up and down its column, and sideways for the
//! index fingers that have two columns. The thumbs drill presses Space and Enter.
use crate::klavaro::{UPSYM, rand_below};
use crate::layout::{Layout, Row};

/// The accuracy to call a drill done, the goal of Klavaro's basic course.
pub const GOAL_ACCURACY: f64 = 95.0;
/// The lines drawn before [`fit_to_stamina`] cuts them to what the fingers take.
const MAX_LINES: usize = 16;
/// The lines of the thumbs drill.
const N_LINES: usize = 4;
const WORDS_PER_LINE: usize = 8;
/// An exercise keeps at least these lines, however tired the finger.
const MIN_LINES: usize = 2;

/// The keystrokes a finger takes in one exercise: the index and the middle finger the most, the
/// ring finger less, the pinky, the weakest finger, half of the index. The thumbs (Space,
/// Enter) are not counted. A design choice: the pinky is the weakest finger and tires first, the
/// ring finger is the least independent; a drill of the strong fingers goes on longer, one of
/// the pinkies stops before the hand hurts.
pub fn finger_budget(finger: u8) -> usize {
    match finger {
        1 | 9 => 140,
        2 | 8 => 200,
        3 | 4 | 6 | 7 => 280,
        _ => usize::MAX,
    }
}

/// The whole lines of `text` while no finger goes over its [`finger_budget`], at least
/// [`MIN_LINES`]. A drill of the pinkies ends sooner than one of the index fingers.
pub fn fit_to_stamina(text: &str, layout: &Layout) -> String {
    let mut load = [0usize; 10];
    let mut fitted = String::new();
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let mut next = load;
        for c in line.chars() {
            if let Some(finger) = layout.finger_of(c) {
                next[finger as usize] += 1;
            }
        }
        if i >= MIN_LINES && (1..=9u8).any(|f| next[f as usize] > finger_budget(f)) {
            break;
        }
        load = next;
        fitted.push_str(line);
    }
    fitted
}
/// The chance to change of row on each key, the drills are about moving the finger.
const ROW_CHANGE: f64 = 0.75;

/// The fingers in the order of the drill selector, the thumbs in the middle.
pub const FINGERS: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

/// The finger after `finger` in the order of the drills, `None` after the last one.
pub fn next_finger(finger: u8) -> Option<u8> {
    let i = FINGERS.iter().position(|f| *f == finger)?;
    FINGERS.get(i + 1).copied()
}

pub fn draw_finger_drill(layout: &Layout, finger: u8) -> String {
    if finger == 5 {
        return draw_thumbs_drill();
    }
    let keys = layout.finger_chars(finger);
    if keys.len() < 2 {
        return draw_thumbs_drill();
    }
    let mut text = String::new();
    let mut last = rand_below(keys.len());
    for _ in 0..MAX_LINES {
        for w in 0..WORDS_PER_LINE {
            for _ in 0..5 {
                last = next_key(&keys, last);
                text.push(keys[last].0);
            }
            text.push(if w + 1 == WORDS_PER_LINE { UPSYM } else { ' ' });
        }
        text.push('\n');
    }
    fit_to_stamina(&text, layout)
}

/// Another key of the finger, most of the time on another row.
fn next_key(keys: &[(char, Row)], last: usize) -> usize {
    let other_rows: Vec<usize> = (0..keys.len()).filter(|i| keys[*i].1 != keys[last].1).collect();
    if !other_rows.is_empty() && fastrand::f64() < ROW_CHANGE {
        return other_rows[rand_below(other_rows.len())];
    }
    let others: Vec<usize> = (0..keys.len()).filter(|i| *i != last).collect();
    others[rand_below(others.len())]
}

/// Short words of the index home keys, separated by Space and ended by Enter.
fn draw_thumbs_drill() -> String {
    const LETTERS: [char; 4] = ['f', 'j', 'd', 'k'];
    let mut text = String::new();
    for _ in 0..N_LINES + 3 {
        let n_words = 2 + rand_below(3);
        for w in 0..n_words {
            for _ in 0..1 + rand_below(2) {
                text.push(LETTERS[rand_below(LETTERS.len())]);
            }
            text.push(if w + 1 == n_words { UPSYM } else { ' ' });
        }
        text.push('\n');
    }
    text
}

/// The keys of the middle finger from the top row down, and the columns of the index, the home
/// column first.
pub fn bounce_keys(layout: &Layout, left: bool) -> (Vec<char>, Vec<Vec<char>>) {
    const ROWS: [Row; 3] = [Row::Top, Row::Home, Row::Bottom];
    let (middle, index) = if left { (3, 4) } else { (7, 6) };
    let in_row = |finger: u8, row: Row| -> Vec<char> {
        layout.finger_chars(finger).into_iter().filter(|(_, r)| *r == row).map(|(c, _)| c).collect()
    };
    let middle_keys: Vec<char> = ROWS.iter().filter_map(|r| in_row(middle, *r).first().copied()).collect();
    let rows: Vec<Vec<char>> = ROWS.iter().map(|r| in_row(index, *r)).collect();
    let n_columns = rows.iter().map(Vec::len).min().unwrap_or(0);
    // The home column is the outer one of the index, on the left of the right hand.
    let columns = (0..n_columns)
        .map(|k| {
            let k = if left { k } else { n_columns - 1 - k };
            rows.iter().map(|row| row[k]).collect()
        })
        .collect();
    (middle_keys, columns)
}

/// As many words on a line of the finger bounce as in the basic lessons.
const WORDS_PER_BOUNCE_LINE: usize = 9;

/// The finger bounce of a hand: the middle finger presses a key, the index runs down its column
/// (top, home, bottom row), the middle finger goes to its next row, the index runs again, for
/// both index columns. Then the same moves in a random order. The case alternates on every
/// letter: on a keyboard with auto shift every other key is held a moment longer.
pub fn draw_bounce(layout: &Layout, left: bool) -> String {
    let (middle_keys, columns) = bounce_keys(layout, left);
    let index_keys: Vec<char> = columns.concat();
    if middle_keys.is_empty() || index_keys.len() < 3 {
        return draw_thumbs_drill();
    }
    let mut words: Vec<Vec<char>> = Vec::new();
    for column in &columns {
        for m in &middle_keys {
            words.push(std::iter::once(*m).chain(column.iter().copied()).collect());
        }
    }
    let n_ordered = words.len();
    // Every line as long as the others: the ordered bounces start the first line, the random
    // ones fill it and the next lines.
    while words.len() < (n_ordered.div_ceil(WORDS_PER_BOUNCE_LINE) + MAX_LINES) * WORDS_PER_BOUNCE_LINE {
        let mut keys = index_keys.clone();
        fastrand::shuffle(&mut keys);
        let m = middle_keys[rand_below(middle_keys.len())];
        words.push(std::iter::once(m).chain(keys.into_iter().take(3)).collect());
    }
    let mut text = String::new();
    for (i, word) in words.iter().enumerate() {
        for (j, c) in word.iter().enumerate() {
            // Every other letter shifted, every other word starts shifted.
            let upper = (i + j) % 2 == 1;
            text.push(if upper { layout.shifted(*c) } else { *c });
        }
        if (i + 1).is_multiple_of(WORDS_PER_BOUNCE_LINE) || i + 1 == words.len() {
            text.push(UPSYM);
            text.push('\n');
        } else {
            text.push(' ');
        }
    }
    fit_to_stamina(&text, layout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::LayoutId;

    #[test]
    fn bounce_lines_have_the_same_number_of_words() {
        for id in LayoutId::ALL {
            let layout = id.build();
            for left in [true, false] {
                let text = draw_bounce(&layout, left);
                for line in text.lines() {
                    assert_eq!(line.split(' ').count(), WORDS_PER_BOUNCE_LINE, "{line:?} on {id:?}");
                }
            }
        }
    }

    #[test]
    fn drills_only_use_the_finger() {
        for id in LayoutId::ALL {
            let layout = id.build();
            for finger in FINGERS {
                let text = draw_finger_drill(&layout, finger);
                assert!(text.ends_with('\n'));
                for c in text.chars().filter(|c| !matches!(*c, ' ' | '\n' | UPSYM)) {
                    if finger != 5 {
                        assert_eq!(layout.finger_of(c), Some(finger), "{c:?} in the {finger} drill on {id:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn bounces() {
        for id in LayoutId::ALL {
            let layout = id.build();
            for (left, fingers) in [(true, [3, 4]), (false, [7, 6])] {
                let text = draw_bounce(&layout, left);
                let first = text.split([' ', UPSYM]).next().unwrap();
                assert_eq!(first, if left { "eRfV" } else { "iUjM" }, "{id:?}");
                for c in text.chars().filter(|c| !matches!(*c, ' ' | '\n' | UPSYM)) {
                    let finger = layout.finger_of(c).unwrap();
                    assert!(fingers.contains(&finger), "{c:?} on {id:?}");
                }
                // The case alternates inside the words.
                for word in text.split([' ', '\n', UPSYM]).filter(|w| !w.is_empty()) {
                    let ups: Vec<bool> = word.chars().map(|c| layout.shifted(c) == c && c.is_alphabetic()).collect();
                    assert!(ups.windows(2).all(|w| w[0] != w[1] || !word.chars().all(char::is_alphabetic)), "{word}");
                }
            }
        }
    }

    /// The keystrokes of each finger in a text.
    fn loads(text: &str, layout: &Layout) -> [usize; 10] {
        let mut load = [0; 10];
        for f in text.chars().filter_map(|c| layout.finger_of(c)) {
            load[f as usize] += 1;
        }
        load
    }

    #[test]
    fn the_pinky_drill_is_shorter_than_the_index_drill() {
        let layout = LayoutId::Corne36.build();
        let pinky = draw_finger_drill(&layout, 1);
        let ring = draw_finger_drill(&layout, 2);
        let index = draw_finger_drill(&layout, 4);
        assert!(pinky.lines().count() < ring.lines().count(), "{pinky}\n{ring}");
        assert!(ring.lines().count() < index.lines().count(), "{ring}\n{index}");
        for (text, finger) in [(&pinky, 1), (&ring, 2), (&index, 4)] {
            assert!(loads(text, &layout)[finger] <= finger_budget(finger as u8));
        }
    }

    #[test]
    fn the_bounces_are_as_long_as_a_lesson() {
        let layout = LayoutId::Corne36.build();
        for left in [true, false] {
            let text = draw_bounce(&layout, left);
            let letters = text.chars().filter(|c| c.is_alphabetic()).count();
            assert!(letters >= 300, "{letters} letters:\n{text}");
            let load = loads(&text, &layout);
            assert!((1..=9).all(|f| load[f] <= finger_budget(f as u8)), "{load:?}");
        }
    }

    #[test]
    fn a_pinky_lesson_stops_at_the_budget_of_the_pinky() {
        let layout = LayoutId::Corne36.build();
        // Every key of both pinkies: a lesson of 8 lines.
        let keys: Vec<char> = [1, 9].iter().flat_map(|f| layout.finger_chars(*f)).map(|(c, _)| c).collect();
        let pinkies = crate::klavaro::basic::draw_mixed(&keys, &[], &[]);
        let fitted = fit_to_stamina(&pinkies, &layout);
        assert!(fitted.lines().count() < pinkies.lines().count());
        assert!(fitted.lines().count() >= MIN_LINES);
        let load = loads(&fitted, &layout);
        assert!(load[1] <= finger_budget(1) && load[9] <= finger_budget(9), "{load:?}");
    }

    #[test]
    fn the_fingers_follow_the_order_of_the_drills() {
        assert_eq!(next_finger(1), Some(2));
        assert_eq!(next_finger(5), Some(6));
        assert_eq!(next_finger(9), None);
        assert_eq!(next_finger(0), None);
    }

    #[test]
    fn the_pinky_moves_vertically() {
        let layout = LayoutId::Corne36.build();
        let text: Vec<char> = draw_finger_drill(&layout, 1).chars().collect();
        // q, a and z: no letter twice in a row.
        assert!(text.windows(2).all(|w| w[0] != w[1] || !w[0].is_alphabetic()));
    }
}
