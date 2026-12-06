//! The basic course, `basic.c` of Klavaro.
use super::{BASIC_LESSONS, KbdGrid, N_BASIC_LESSONS, UPSYM, rand_below, to_lower};

/// Klavaro asks for this accuracy to go to the next lesson, `goal.basic.accuracy`.
pub const GOAL_ACCURACY: f64 = 95.0;
const N_LINES: usize = 8;

/// `basic_init_char_set`: the characters of a lesson (1 based), the `1` of the masks on the
/// lower and then the upper chars of the keyboard grid.
pub fn lesson_char_set(lesson: usize, grid: &KbdGrid) -> Vec<char> {
    let lesson = lesson.clamp(1, N_BASIC_LESSONS);
    let lines: Vec<&str> = BASIC_LESSONS.lines().skip((lesson - 1) * 11 + 1).take(9).collect();
    let mut char_set = Vec::new();
    for (i, mask) in lines.iter().take(4).enumerate() {
        for (j, bit) in mask.chars().take(14).enumerate() {
            let c = grid.lochars[i][j];
            if bit == '1' && is_graph(c) {
                char_set.push(to_lower(c));
            }
        }
    }
    for (i, mask) in lines.iter().skip(5).take(4).enumerate() {
        for (j, bit) in mask.chars().take(14).enumerate() {
            let c = grid.upchars[i][j];
            if bit == '1' && is_graph(c) {
                char_set.push(to_lower(c));
            }
        }
    }
    // A keyboard without some of the keys, a modifier where QWERTY has `,` on the Corne: the
    // home keys of the same fingers come along, a lesson needs two characters.
    if char_set.len() < 2 {
        for (i, mask) in lines.iter().take(4).enumerate() {
            for (j, bit) in mask.chars().take(14).enumerate() {
                // The bottom and the number rows are shifted by one column.
                let home = if i == 0 || i == 3 { j.checked_sub(1) } else { Some(j) };
                if let Some(c) = home.map(|h| grid.lochars[2][h])
                    && bit == '1'
                    && is_graph(c)
                    && !char_set.contains(&c)
                {
                    char_set.push(c);
                }
            }
        }
    }
    char_set
}

fn is_graph(c: char) -> bool {
    !c.is_whitespace() && !c.is_control()
}

/// The characters of a lesson not in the lessons before it, the ones it teaches.
pub fn new_chars(lesson: usize, grid: &KbdGrid) -> Vec<char> {
    let before = crate::course::learned_chars(grid, lesson.saturating_sub(1));
    lesson_char_set(lesson, grid).into_iter().filter(|c| !before.contains(c)).collect()
}

/// `basic_draw_lesson`: 8 lines of 9 words of 5 random characters of the lesson.
///
/// The characters are drawn from a pool without repetition until the pool is empty, the pool is
/// doubled for the lessons with 5 to 13 characters. The new keys of a lesson that also goes over
/// the keys learned before (`emphasis`) come about half of the time: they are learned, the others
/// are not forgotten.
pub fn draw_lesson(char_set: &[char], emphasis: &[char]) -> String {
    draw_mixed(char_set, emphasis, &[])
}

/// The share of the drill of the new keys, of the keys of the lesson before, and of the older
/// ones: the new keys are learned, the ones just learned reinforced, the others kept. See
/// `reports/Cumulative key introduction in drills.md` and AGENTS.md.
pub const NEW_SHARE: f64 = 0.45;
pub const RECENT_SHARE: f64 = 0.30;

/// [`draw_lesson`] with the keys of the lesson before, `recent`, coming more often than the
/// older ones: [`NEW_SHARE`] of new keys, [`RECENT_SHARE`] of recent ones, the rest older,
/// the share of a missing group of known keys going to the other one. Without new keys, each key as often.
pub fn draw_mixed(char_set: &[char], new: &[char], recent: &[char]) -> String {
    let mut text = String::new();
    if char_set.len() < 2 {
        return text;
    }
    let new: Vec<char> = new.iter().copied().filter(|c| char_set.contains(c)).collect();
    let recent: Vec<char> = recent.iter().copied().filter(|c| char_set.contains(c) && !new.contains(c)).collect();
    let old: Vec<char> = char_set.iter().copied().filter(|c| !new.contains(c) && !recent.contains(c)).collect();
    // The copies of each key in the pool, a pool of about `SLOTS` keys.
    const SLOTS: f64 = 60.0;
    let copies = if char_set.len() > 4 && char_set.len() < 14 { 2 } else { 1 };
    let pool_of: Vec<(char, usize)> = if new.is_empty() || new.len() == char_set.len() {
        char_set.iter().map(|c| (*c, copies)).collect()
    } else {
        // The new keys keep their share, the one of a missing group goes to the other known keys.
        let known = 1.0 - NEW_SHARE;
        let recent_share = match (recent.is_empty(), old.is_empty()) {
            (true, _) => 0.0,
            (false, true) => known,
            (false, false) => RECENT_SHARE,
        };
        let shares = [(NEW_SHARE, &new), (recent_share, &recent), (known - recent_share, &old)];
        shares
            .iter()
            .filter(|(_, g)| !g.is_empty())
            .flat_map(|(share, group)| {
                let n = ((share * SLOTS / group.len() as f64).round() as usize).max(1);
                group.iter().map(move |c| (*c, n))
            })
            .collect()
    };
    let fill_pool = |pool: &mut Vec<char>| {
        pool.clear();
        for (c, n) in &pool_of {
            pool.extend(std::iter::repeat_n(*c, *n));
        }
    };
    let mut pool = Vec::new();
    fill_pool(&mut pool);
    for i in 0..N_LINES {
        for j in 0..9 {
            for _ in 0..5 {
                text.push(pool.swap_remove(rand_below(pool.len())));
                if pool.is_empty() {
                    fill_pool(&mut pool);
                }
            }
            text.push(if j == 8 { UPSYM } else { ' ' });
        }
        text.push('\n');
        if pool.len() == 2 && i >= N_LINES / 2 - 1 {
            break;
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_lessons_are_the_home_row() {
        let grid = KbdGrid::qwerty_us();
        assert_eq!(lesson_char_set(1, &grid), vec!['f', 'j']);
        assert_eq!(lesson_char_set(5, &grid), vec!['a', 's', 'd', 'f']);
    }

    #[test]
    fn klavaros_lesson_40_comes_a_pair_at_a_time() {
        let layout = crate::layout::corne36();
        let grid = layout.klavaro_grid();
        // The shifted 1 to 4 and 7 to 0 of the lessons 37 to 39, then the whole shifted row as
        // the whole number row of lesson 35, then a pair more each time with the keys before.
        assert_eq!(lesson_char_set(39, &grid), vec!['!', '@', '#', '$', '&', '*', '(', ')']);
        let row: Vec<char> = "!@#$%^&*()".chars().collect();
        assert_eq!(lesson_char_set(40, &grid), row);
        assert_eq!(new_chars(40, &grid), vec!['%', '^']);
        assert_eq!(new_chars(41, &grid), vec!['-', '=']);
        assert!(row.iter().all(|c| lesson_char_set(41, &grid).contains(c)));
        assert_eq!(new_chars(42, &grid), vec!['_', '+']);
        assert_eq!(lesson_char_set(42, &grid).len(), 14);
        assert_eq!(new_chars(43, &grid), vec!['`', '~']);
        assert_eq!(lesson_char_set(43, &grid).len(), 16);
        assert_eq!(new_chars(35, &grid), vec!['5', '6']);
        assert_eq!(crate::klavaro::BASIC_LESSONS.lines().count(), crate::klavaro::N_BASIC_LESSONS * 11);
    }

    #[test]
    fn the_new_keys_come_half_of_the_time() {
        let set: Vec<char> = "!@#$%^&*()".chars().collect();
        let text = draw_lesson(&set, &['%', '^']);
        let typed: Vec<char> = text.chars().filter(|c| set.contains(c)).collect();
        let new = typed.iter().filter(|c| matches!(c, '%' | '^')).count() as f64 / typed.len() as f64;
        assert!((0.38..0.58).contains(&new), "{new}");
        // Every key of the lesson still comes.
        assert!(set.iter().all(|c| typed.contains(c)));
        // Without new keys, as Klavaro: each key as often.
        let plain = draw_lesson(&set, &[]);
        let count = |c: char| plain.chars().filter(|x| *x == c).count() as i64;
        assert!((count('%') - count('!')).abs() <= 2);
    }

    #[test]
    fn the_keys_just_learned_come_more_than_the_older_ones() {
        let set: Vec<char> = "-\\=/{}[]".chars().collect();
        let text = draw_mixed(&set, &['[', ']'], &['{', '}']);
        let typed: Vec<char> = text.chars().filter(|c| set.contains(c)).collect();
        let share = |keys: &str| typed.iter().filter(|c| keys.contains(**c)).count() as f64 / typed.len() as f64;
        let (new, recent, old) = (share("[]"), share("{}"), share("-\\=/"));
        assert!((0.35..0.55).contains(&new), "{new}");
        assert!((0.2..0.4).contains(&recent), "{recent}");
        assert!((0.15..0.35).contains(&old), "{old}");
        assert!(set.iter().all(|c| typed.contains(c)));
    }

    #[test]
    fn every_lesson_has_characters() {
        let grid = KbdGrid::qwerty_us();
        for lesson in 1..=N_BASIC_LESSONS {
            let set = lesson_char_set(lesson, &grid);
            assert!(set.len() >= 2, "lesson {lesson}: {set:?}");
            let text = draw_lesson(&set, &[]);
            assert!(text.ends_with('\n'));
            assert!(text.chars().all(|c| set.contains(&c) || " \n".contains(c) || c == UPSYM));
        }
    }
}

