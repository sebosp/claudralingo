//! The evaluation of the touches and the final results, `tutor.c` of Klavaro.
//!
//! Klavaro uses `tutor_eval_forward` for the basic, adaptability and velocity exercises, where
//! backspace only beeps, and `tutor_eval_forward_backward` for the fluidness exercises. Here
//! every exercise uses `tutor_eval_forward_backward`: a wrong touch moves forward, the following
//! touches are wrong until the errors are erased with backspace, and the retyped characters count
//! as errors. Backspace also goes back over the right characters, as far as wanted (a key hit
//! with the wrong finger, typed again with the right one): the errors counted stay, the clock
//! runs on, and the characters typed again count neither as touches nor as errors.
use super::accuracy::Accuracy;
use super::{BACKSPACE, HYPER_BACKSPACE, KbdGrid};

/// The fluidness exercises are not logged with less touches than this, `MIN_CHARS_TO_LOG`.
pub const MIN_CHARS_TO_LOG: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharState {
    Untouched,
    Correct,
    Wrong,
    /// Typed correctly after a correction, Klavaro's `char_retouched`.
    Retouched,
    /// Passed over with the arrows, not typed (the code of the books).
    Skipped,
}

/// Klavaro's `TutorQuery` without the intro, the first touch starts the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Start,
    ProcessTouches,
    End,
}

/// What a touch did, for the animations and the per key statistics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    /// Klavaro beeps: a backspace without errors to erase, or a touch after the end.
    Beep,
    Correct {
        expected: char,
        /// `None` when retyped after a correction.
        touch_time: Option<f64>,
    },
    Wrong {
        expected: char,
        typed: char,
        /// Only the first error of a sequence is accumulated.
        first: bool,
    },
    Erased,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Results {
    pub accuracy: f64,
    /// Words per minute, 12 times the correct touches per second.
    pub velocity: f64,
    pub fluidness: f64,
    pub elapsed: f64,
    pub n_touchs: usize,
    pub n_errors: usize,
}

/// Between the words: a space, the end of a line.
fn is_gap(c: char) -> bool {
    c.is_whitespace() || c == super::UPSYM
}

#[derive(Debug, Clone)]
pub struct Tutor {
    pub text: Vec<char>,
    pub states: Vec<CharState>,
    pub cursor: usize,
    pub query: Query,
    pub n_touchs: usize,
    pub n_errors: usize,
    /// The number of wrong characters before the cursor, to be erased.
    pub retro_pos: usize,
    correcting: usize,
    touch_times: Vec<f64>,
    last_touch: f64,
    start: f64,
    /// Paused since then: the time stands still until [`Tutor::resume`].
    paused_at: Option<f64>,
    pub results: Option<Results>,
    /// A slip is one error: the first wrong key counts, not the keys typed after it nor the
    /// ones typed again after backspace. Klavaro counts every character typed again.
    pub one_error_per_slip: bool,
    /// A wrong key does not move the cursor: the same character is typed again, without
    /// backspace (the setting "Fix mistakes with Backspace" off).
    pub stop_on_error: bool,
    /// The character at the cursor was missed, it counts as an error once typed right.
    missed_here: bool,
    /// The character of the slip being fixed: with one error per slip, only it is retouched,
    /// the keys typed on after it are typed again as new keys.
    slip_at: Option<usize>,
    /// The characters typed right once, then gone back over with backspace: typed again, they
    /// count nothing.
    went_back: Vec<bool>,
}

impl Tutor {
    pub fn new(text: &str) -> Self {
        let text: Vec<char> = text.chars().collect();
        Tutor {
            states: vec![CharState::Untouched; text.len()],
            went_back: vec![false; text.len()],
            text,
            cursor: 0,
            query: Query::Start,
            n_touchs: 0,
            n_errors: 0,
            retro_pos: 0,
            correcting: 0,
            touch_times: Vec::new(),
            last_touch: 0.0,
            start: 0.0,
            paused_at: None,
            results: None,
            one_error_per_slip: true,
            stop_on_error: false,
            missed_here: false,
            slip_at: None,
        }
    }

    /// Klavaro's way of counting: every character typed again after backspace is an error.
    pub fn klavaro(text: &str) -> Self {
        Tutor { one_error_per_slip: false, ..Tutor::new(text) }
    }

    pub fn current_char(&self) -> Option<char> {
        self.text.get(self.cursor).copied()
    }

    /// The character to type next: the one at the cursor, or backspace while there are errors.
    pub fn expected(&self) -> Option<char> {
        match self.query {
            Query::End => None,
            _ if self.retro_pos > 0 => Some(BACKSPACE),
            _ => self.current_char(),
        }
    }

    /// The first character waiting to be erased: a wrong key moves on, the text stays red until
    /// backspace comes back to it.
    pub fn first_to_erase(&self) -> Option<usize> {
        if self.retro_pos == 0 {
            return None;
        }
        self.states.iter().position(|s| *s == CharState::Wrong)
    }

    /// The characters before `end` are done with: the cursor went past them and backspace will
    /// not come back to them.
    pub fn is_done_before(&self, end: usize) -> bool {
        self.query == Query::End || (self.retro_pos == 0 && self.cursor >= end)
    }

    /// The elapsed time since the first touch, without the pauses.
    pub fn elapsed(&self, now: f64) -> f64 {
        match (self.query, self.results) {
            (_, Some(results)) => results.elapsed,
            (Query::Start, _) => 0.0,
            _ => self.paused_at.unwrap_or(now) - self.start,
        }
    }

    /// The time stops at `at`, a moment after the last touch at most.
    pub fn pause(&mut self, at: f64) {
        if self.paused_at.is_none() && self.query == Query::ProcessTouches {
            self.paused_at = Some(at.max(self.last_touch));
        }
    }

    /// The time goes on from `now`: the pause counts neither in the elapsed time nor in the time
    /// of the next touch.
    pub fn resume(&mut self, now: f64) {
        if let Some(at) = self.paused_at.take() {
            let pause = (now - at).max(0.0);
            self.start += pause;
            self.last_touch += pause;
        }
    }

    /// The start of the next word after the cursor, or the end of the text.
    pub fn next_word(&self) -> usize {
        let text = &self.text;
        let mut i = self.cursor;
        while i < text.len() && !is_gap(text[i]) {
            i += 1;
        }
        while i < text.len() && is_gap(text[i]) {
            i += 1;
        }
        i
    }

    /// The start of the word of the cursor, or of the one before when it is at its start.
    pub fn previous_word(&self) -> usize {
        let text = &self.text;
        let mut i = self.cursor;
        while i > 0 && is_gap(text[i - 1]) {
            i -= 1;
        }
        while i > 0 && !is_gap(text[i - 1]) {
            i -= 1;
        }
        i
    }

    /// The first character of the line (the paragraph) starting at `start`, after its spaces.
    fn indented(&self, start: usize) -> usize {
        let mut i = start;
        while i < self.text.len() && self.text[i] == ' ' {
            i += 1;
        }
        i
    }

    /// The start of the line after the one of the cursor, its indentation passed; the end of the
    /// text after the last one.
    pub fn next_line(&self) -> usize {
        match self.text[self.cursor.min(self.text.len())..].iter().position(|c| *c == '\n') {
            Some(n) => self.indented(self.cursor + n + 1),
            None => self.text.len(),
        }
    }

    /// The start of the line of the cursor, or of the line before when it is there already.
    pub fn previous_line(&self) -> usize {
        let line_start = |end: usize| self.text[..end].iter().rposition(|c| *c == '\n').map_or(0, |n| n + 1);
        let here = self.indented(line_start(self.cursor));
        if self.cursor > here || here == 0 {
            return here.min(self.cursor);
        }
        let start = line_start(self.cursor);
        if start == 0 { 0 } else { self.indented(line_start(start - 1)) }
    }

    /// At the start of a line, the first character after its indentation.
    pub fn next_word_from_line_start(&self) -> usize {
        self.indented(self.cursor)
    }

    /// The cursor moved without typing, the arrows of the books: forward, the characters passed
    /// are skipped; back, they are to type again. Not while errors wait to be erased. The time
    /// spent moving is not typing time. `Finished` past the end of the text.
    pub fn move_to(&mut self, target: usize, now: f64) -> Outcome {
        if self.query == Query::End || self.retro_pos > 0 {
            return Outcome::Beep;
        }
        let target = target.min(self.text.len());
        if target == self.cursor {
            return Outcome::Beep;
        }
        if self.query == Query::ProcessTouches {
            self.start += (now - self.last_touch).max(0.0);
            self.last_touch = now;
        }
        if target > self.cursor {
            for i in self.cursor..target {
                if self.text[i] != '\n' {
                    self.states[i] = CharState::Skipped;
                }
            }
        } else {
            for i in target..self.cursor {
                // Typed right and gone back over: typed again, it counts nothing.
                self.went_back[i] = matches!(self.states[i], CharState::Correct | CharState::Retouched);
                self.states[i] = CharState::Untouched;
            }
        }
        self.missed_here = false;
        self.slip_at = None;
        if target >= self.text.len() {
            let elapsed = if self.query == Query::Start { 0.0 } else { now - self.start };
            self.query = Query::End;
            self.results = Some(self.calc_stats(elapsed));
            return Outcome::Finished;
        }
        self.cursor = target;
        Outcome::Erased
    }

    fn advance(&mut self) -> bool {
        if self.cursor + 1 < self.text.len() {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    /// `tutor_process_touch` for the touches while the exercise runs, `now` in seconds.
    pub fn process_touch(&mut self, user_chr: char, now: f64, accur: &mut Accuracy, grid: &KbdGrid) -> Outcome {
        match self.query {
            Query::End => return Outcome::Beep,
            Query::Start => {
                if user_chr == BACKSPACE || user_chr == HYPER_BACKSPACE {
                    return Outcome::Beep;
                }
                self.query = Query::ProcessTouches;
                self.start = now;
                self.last_touch = now;
            }
            Query::ProcessTouches => {}
        }
        let outcome = self.eval_forward_backward(user_chr, now, accur, grid);
        if outcome == Outcome::Finished {
            self.query = Query::End;
            self.results = Some(self.calc_stats(now - self.start));
        }
        outcome
    }

    /// `tutor_eval_forward_backward`
    fn eval_forward_backward(&mut self, user_chr: char, now: f64, accur: &mut Accuracy, grid: &KbdGrid) -> Outcome {
        if user_chr == BACKSPACE || user_chr == HYPER_BACKSPACE {
            self.last_touch = now;
            if self.cursor == 0 {
                return Outcome::Beep;
            }
            self.cursor -= 1;
            if self.text[self.cursor] == '\n' {
                if self.cursor == 0 {
                    self.cursor += 1;
                    return Outcome::Beep;
                }
                self.cursor -= 1;
            }
            if self.retro_pos > 0 {
                // An error erased.
                self.retro_pos -= 1;
                self.correcting += 1;
            } else {
                // A right character gone back over: typed again, it counts nothing.
                self.went_back[self.cursor] = true;
            }
            self.states[self.cursor] = CharState::Untouched;
            if user_chr == HYPER_BACKSPACE && self.retro_pos > 0 {
                return self.eval_forward_backward(HYPER_BACKSPACE, now, accur, grid);
            }
            return Outcome::Erased;
        }

        let real_chr = self.text[self.cursor];
        if self.stop_on_error {
            return self.eval_in_place(user_chr, real_chr, now, accur, grid);
        }
        // Klavaro takes Enter for a space too ("the line breaking bug"), not here: Space is
        // the habit to build, Enter only ends the lines (¶).

        let redo = crate::language::accepts(user_chr, real_chr) && self.retro_pos == 0 && self.went_back[self.cursor];
        let outcome = if redo {
            // Typed right before and gone back over: right again, nothing to count.
            self.went_back[self.cursor] = false;
            self.last_touch = now;
            self.states[self.cursor] = CharState::Correct;
            Outcome::Correct { expected: real_chr, touch_time: None }
        } else if crate::language::accepts(user_chr, real_chr) && self.retro_pos == 0 {
            self.n_touchs += 1;
            let touch_time = now - self.last_touch;
            self.touch_times.push(touch_time);
            self.last_touch = now;
            let retouched = if self.one_error_per_slip {
                self.slip_at == Some(self.cursor)
            } else {
                self.correcting != 0
            };
            if retouched {
                self.slip_at = None;
                self.states[self.cursor] = CharState::Retouched;
                if !self.one_error_per_slip {
                    self.n_errors += 1;
                }
                Outcome::Correct { expected: real_chr, touch_time: None }
            } else {
                self.states[self.cursor] = CharState::Correct;
                accur.correct(real_chr, touch_time, grid);
                Outcome::Correct { expected: real_chr, touch_time: Some(touch_time) }
            }
        } else {
            self.last_touch = now;
            self.states[self.cursor] = CharState::Wrong;
            self.went_back[self.cursor] = false;
            self.retro_pos += 1;
            let first = self.retro_pos == 1;
            if first {
                accur.wrong(real_chr, grid);
                self.slip_at = Some(self.cursor);
                if self.one_error_per_slip {
                    self.n_errors += 1;
                }
            }
            Outcome::Wrong { expected: real_chr, typed: user_chr, first }
        };

        if !redo {
            self.correcting = self.correcting.saturating_sub(1);
        }

        // Go forward and test the end of the text.
        if !self.advance() {
            if self.retro_pos == 0 {
                return Outcome::Finished;
            }
            self.retro_pos -= 1;
        }
        // Test the end of the paragraph.
        if self.text[self.cursor] == '\n' && !self.advance() && self.retro_pos == 0 {
            return Outcome::Finished;
        }
        outcome
    }

    /// A wrong key keeps the cursor on the character, red until it is typed right: then it is
    /// one error, as a character fixed with backspace in Klavaro.
    fn eval_in_place(&mut self, user_chr: char, real_chr: char, now: f64, accur: &mut Accuracy, grid: &KbdGrid) -> Outcome {
        if !crate::language::accepts(user_chr, real_chr) {
            self.last_touch = now;
            self.states[self.cursor] = CharState::Wrong;
            let first = !self.missed_here;
            if first {
                self.missed_here = true;
                accur.wrong(real_chr, grid);
            }
            return Outcome::Wrong { expected: real_chr, typed: user_chr, first };
        }
        self.n_touchs += 1;
        let touch_time = now - self.last_touch;
        self.touch_times.push(touch_time);
        self.last_touch = now;
        let outcome = if self.missed_here {
            self.missed_here = false;
            self.states[self.cursor] = CharState::Retouched;
            self.n_errors += 1;
            Outcome::Correct { expected: real_chr, touch_time: None }
        } else {
            self.states[self.cursor] = CharState::Correct;
            accur.correct(real_chr, touch_time, grid);
            Outcome::Correct { expected: real_chr, touch_time: Some(touch_time) }
        };
        if !self.advance() {
            return Outcome::Finished;
        }
        if self.text[self.cursor] == '\n' && !self.advance() {
            return Outcome::Finished;
        }
        outcome
    }

    /// `tutor_calc_stats`: accuracy, velocity and the "magic" fluidness.
    fn calc_stats(&self, elapsed: f64) -> Results {
        let elapsed = elapsed.max(1e-3);
        let n_touchs = self.n_touchs.max(1) as f64;
        let accuracy = 100.0 * (1.0 - self.n_errors as f64 / n_touchs);
        let touchs_per_second = (self.n_touchs - self.n_errors.min(self.n_touchs)) as f64 / elapsed;
        let velocity = 12.0 * touchs_per_second;

        let samples: Vec<f64> = self
            .touch_times
            .iter()
            .skip(2)
            .map(|t| (1.0 / t.max(1.0e-8)).sqrt())
            .collect();
        let i = samples.len() + 2;
        let mut average = samples.iter().sum::<f64>() / (if i == 2 { 3 } else { i } - 2) as f64;
        if average <= 0.0 {
            average = 1.0e-9;
        }
        let sum: f64 = samples.iter().map(|s| (s - average) * (s - average)).sum();
        let standard_deviation = (sum / (i.max(4) - 3) as f64).sqrt();
        let fluidness = (100.0 * (1.0 - standard_deviation / average)).max(2.0);
        Results {
            accuracy,
            velocity,
            fluidness,
            elapsed,
            n_touchs: self.n_touchs,
            n_errors: self.n_errors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_counts_neither_in_the_time_nor_in_the_next_touch() {
        let grid = KbdGrid::qwerty_us();
        let mut accuracy = Accuracy::default();
        let mut tutor = Tutor::new("ab");
        tutor.process_touch('a', 10.0, &mut accuracy, &grid);
        assert_eq!(tutor.elapsed(12.0), 2.0);
        tutor.pause(10.0);
        assert_eq!(tutor.elapsed(30.0), 0.0);
        tutor.resume(30.0);
        assert_eq!(tutor.elapsed(31.0), 1.0);
        assert_eq!(tutor.process_touch('b', 31.0, &mut accuracy, &grid), Outcome::Finished);
        let results = tutor.results.unwrap();
        assert_eq!(results.elapsed, 1.0);
        assert_eq!(tutor.touch_times, vec![0.0, 1.0]);
    }

    fn type_str(tutor: &mut Tutor, s: &str, t: &mut f64, accur: &mut Accuracy) -> Outcome {
        let grid = KbdGrid::qwerty_us();
        let mut last = Outcome::Beep;
        for c in s.chars() {
            *t += 0.2;
            last = tutor.process_touch(c, *t, accur, &grid);
        }
        last
    }

    #[test]
    fn a_wrong_line_end_is_not_done_until_it_is_fixed() {
        let mut tutor = Tutor::new("fj\u{b6}\nfj\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        // Space instead of Enter: the cursor is on the next line, the red ¶ behind it.
        type_str(&mut tutor, "fj ", &mut t, &mut accur);
        assert_eq!(tutor.cursor, 4);
        assert_eq!(tutor.first_to_erase(), Some(2));
        assert!(!tutor.is_done_before(3));
        type_str(&mut tutor, &BACKSPACE.to_string(), &mut t, &mut accur);
        assert_eq!(tutor.cursor, 2);
        assert_eq!(tutor.first_to_erase(), None);
        assert!(!tutor.is_done_before(3));
        type_str(&mut tutor, "\u{b6}", &mut t, &mut accur);
        assert!(tutor.is_done_before(3));
    }

    #[test]
    fn enter_is_not_a_space() {
        let mut tutor = Tutor::new("fj fj\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        type_str(&mut tutor, "fj\u{b6}", &mut t, &mut accur);
        assert_eq!(tutor.states[2], CharState::Wrong);
        assert_eq!(tutor.retro_pos, 1);
    }

    #[test]
    fn without_backspace_the_cursor_waits() {
        let mut tutor = Tutor { stop_on_error: true, ..Tutor::new("fj fj\u{b6}\n") };
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        type_str(&mut tutor, "fkk", &mut t, &mut accur);
        assert_eq!(tutor.cursor, 1);
        assert_eq!(tutor.states[2], CharState::Untouched);
        type_str(&mut tutor, "j fj\u{b6}", &mut t, &mut accur);
        assert_eq!(tutor.query, Query::End);
        assert_eq!(tutor.n_errors, 1);
    }

    #[test]
    fn a_slip_is_one_error() {
        let mut tutor = Tutor::new("fj fj\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        // j missed, then two more keys typed on: one slip, back with backspace.
        type_str(&mut tutor, "fkxx", &mut t, &mut accur);
        assert_eq!(tutor.retro_pos, 3);
        assert_eq!(tutor.expected(), Some(BACKSPACE));
        type_str(&mut tutor, "\u{8}\u{8}\u{8}j fj\u{b6}", &mut t, &mut accur);
        assert_eq!(tutor.query, Query::End);
        assert_eq!(tutor.states[1], CharState::Retouched);
        // The keys typed on after the slip are not retouched: they were typed again as new.
        assert_eq!(tutor.states[2], CharState::Correct);
        assert_eq!(tutor.states[3], CharState::Correct);
        assert_eq!(tutor.n_errors, 1);
    }

    #[test]
    fn only_the_missed_key_of_a_slip_is_retouched() {
        let mut tutor = Tutor::new("asdf a\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        type_str(&mut tutor, "qsdf", &mut t, &mut accur);
        type_str(&mut tutor, "\u{8}\u{8}\u{8}\u{8}asdf a\u{b6}", &mut t, &mut accur);
        assert_eq!(tutor.query, Query::End);
        assert_eq!(
            tutor.states[..4],
            [CharState::Retouched, CharState::Correct, CharState::Correct, CharState::Correct]
        );
        assert_eq!(tutor.n_errors, 1);
        // The keys after the slip count as hits for their statistics, the missed one does not.
        assert_eq!(accur.terror[0].ch, 'a');
    }

    #[test]
    fn backspace_erases_the_errors_and_retyped_chars_count() {
        let mut tutor = Tutor::klavaro("fj fj\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        type_str(&mut tutor, "fk", &mut t, &mut accur);
        assert_eq!(tutor.retro_pos, 1);
        assert_eq!(tutor.expected(), Some(BACKSPACE));
        // The errors block the progress until erased.
        type_str(&mut tutor, " ", &mut t, &mut accur);
        assert_eq!(tutor.retro_pos, 2);
        type_str(&mut tutor, "\u{8}\u{8}", &mut t, &mut accur);
        assert_eq!(tutor.retro_pos, 0);
        assert_eq!(tutor.cursor, 1);
        assert_eq!(tutor.states[1], CharState::Untouched);
        // Backspace over the right f: typed again, it counts nothing.
        assert_eq!(type_str(&mut tutor, "\u{8}", &mut t, &mut accur), Outcome::Erased);
        assert_eq!(tutor.cursor, 0);
        let last = type_str(&mut tutor, "fj fj\u{b6}", &mut t, &mut accur);
        assert_eq!(last, Outcome::Finished);
        // Two erased characters, the next two typed count as errors.
        assert_eq!(tutor.states[1], CharState::Retouched);
        assert_eq!(tutor.states[2], CharState::Retouched);
        assert_eq!(tutor.states[3], CharState::Correct);
        let results = tutor.results.unwrap();
        assert_eq!(results.n_touchs, 6);
        assert_eq!(results.n_errors, 2);
        assert_eq!(accur.terror[0].ch, 'j');
    }

    #[test]
    fn backspace_goes_back_over_the_right_characters_and_the_errors_stay() {
        let mut tutor = Tutor::new("asdf a\u{b6}\n");
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        // s missed and fixed: one error. Then d and f typed right, with the wrong fingers.
        type_str(&mut tutor, "ax\u{8}sdf", &mut t, &mut accur);
        assert_eq!((tutor.n_errors, tutor.n_touchs, tutor.cursor), (1, 4, 4));
        // Back over the two right ones, and over the retouched s: no beep, nothing erased.
        assert_eq!(type_str(&mut tutor, "\u{8}\u{8}\u{8}", &mut t, &mut accur), Outcome::Erased);
        assert_eq!(tutor.cursor, 1);
        assert_eq!(tutor.expected(), Some('s'));
        assert_eq!(tutor.states[1..4], [CharState::Untouched; 3]);
        // Typed again: no new touches, no new errors, the clock ran on.
        let last = type_str(&mut tutor, "sdf a\u{b6}", &mut t, &mut accur);
        assert_eq!(last, Outcome::Finished);
        assert_eq!(tutor.states[..4], [CharState::Correct, CharState::Correct, CharState::Correct, CharState::Correct]);
        let results = tutor.results.unwrap();
        assert_eq!((results.n_errors, results.n_touchs), (1, 7));
        assert!(results.elapsed > 0.2 * 11.0);
        // A wrong key after going back is a new error.
        let mut tutor = Tutor::new("asdf\u{b6}\n");
        type_str(&mut tutor, "asd\u{8}\u{8}x", &mut t, &mut accur);
        assert_eq!((tutor.n_errors, tutor.retro_pos), (1, 1));
        // At the start there is nothing to go back over.
        assert_eq!(type_str(&mut Tutor::new("as\u{b6}\n"), "\u{8}", &mut t, &mut accur), Outcome::Beep);
    }

    #[test]
    fn the_arrows_skip_words_and_lines() {
        let mut tutor = Tutor::new("def f():\u{b6}\n    return 1\u{b6}\nend\u{b6}\n");
        assert_eq!(tutor.next_word(), 4);
        assert_eq!(tutor.move_to(tutor.next_word(), 1.0), Outcome::Erased);
        assert_eq!(tutor.states[0], CharState::Skipped);
        // The next line from its indentation on.
        assert_eq!(tutor.next_line(), 14);
        tutor.move_to(tutor.next_line(), 2.0);
        assert_eq!(tutor.current_char(), Some('r'));
        // Back to the start of the line, then of the line before.
        tutor.move_to(tutor.next_word(), 3.0);
        assert_eq!(tutor.previous_line(), 14);
        tutor.move_to(14, 4.0);
        assert_eq!(tutor.previous_line(), 0);
        tutor.move_to(0, 5.0);
        assert_eq!(tutor.states[0], CharState::Untouched);
        // Past the last line, the end.
        tutor.move_to(tutor.next_line(), 6.0);
        tutor.move_to(tutor.next_line(), 6.0);
        assert_eq!(tutor.move_to(tutor.next_line(), 7.0), Outcome::Finished);
        assert_eq!(tutor.results.unwrap().n_touchs, 0);
    }
}
