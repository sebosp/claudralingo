//! The difficulty of the exercises, a setting: Normal asks for the requirements of the
//! exercises as they are written (Klavaro's goals, the speeds of [`crate::game::speed_goal`]),
//! the other levels scale them. All the numbers are here, to tune them in one place.
//!
//! How a level scales a requirement, by its factor `f` of [`REQUIREMENT`]:
//! - a speed (words per minute) is multiplied by `f`: Novice asks 80% of the speed, Hard 110%;
//! - an accuracy is not multiplied, 110% of 95% would be over 100%: the errors allowed are
//!   divided by `f`, 95% (5% of errors) becomes 93.75% on Novice (6.25%), 95.45% on Hard;
//! - Hardcore also fails an exercise at its first wrong key: it starts over.
//!
//! A session keeps the level it was played at and is graded by it, see
//! [`crate::progress::Session::difficulty`].
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum Difficulty {
    Novice,
    #[default]
    Normal,
    Hard,
    Hardcore,
}

/// The factor of the requirements of each level, in the order of [`Difficulty::ALL`].
pub const REQUIREMENT: [f64; 4] = [0.8, 1.0, 1.1, 1.2];

/// The Survivor games, see `docs/survivor.md`: the words per minute the words come at, the
/// shield points (of 100) gained per second without a hit, and the longest words, in the order
/// of [`Difficulty::ALL`].
pub const SURVIVOR_WPM: [f64; 4] = [12.0, 18.0, 24.0, 30.0];
pub const SURVIVOR_SHIELD_PER_SECOND: [f32; 4] = [4.0, 3.0, 2.0, 1.0];
/// The shield points gained per letter of a word shot down: the long words give more.
pub const SURVIVOR_SHIELD_PER_LETTER: [f32; 4] = [3.0, 2.0, 1.5, 1.0];
pub const SURVIVOR_MAX_WORD: [usize; 4] = [5, 7, 9, 12];
/// The seconds a word takes from the edge to the player, in the order of [`Difficulty::ALL`].
pub const SURVIVOR_APPROACH_SECONDS: [f32; 4] = [16.0, 13.0, 11.0, 9.0];
/// The share of the words thrown that are fresh (the last lesson passed, the last hanzi
/// learned), the rest known for longer; in the order of [`Difficulty::ALL`]. Reached after
/// [`SURVIVOR_NEW_SHARE_RAMP`] seconds, from none at the start. See
/// `reports/Known and new items in practice games.md`: about one word in ten, up to two for
/// the strong players.
pub const SURVIVOR_NEW_SHARE: [f32; 4] = [0.05, 0.10, 0.15, 0.20];
pub const SURVIVOR_NEW_SHARE_RAMP: f32 = 60.0;
/// The fewest words a pool holds: the lessons ahead fill it up when the ones passed give fewer.
pub const SURVIVOR_MIN_POOL: usize = 24;
/// The ink warrior: the pinyin shows under a hanzi word once it has this share of its way left
/// to the player (1.0 from the start), never with `None`; in the order of [`Difficulty::ALL`].
pub const SURVIVOR_PINYIN_REVEAL: [Option<f32>; 4] = [Some(1.0), Some(0.5), None, None];
/// The rate rises by one word per minute every this many seconds, at every level.
pub const SURVIVOR_RAMP_SECONDS: f32 = 20.0;

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [Difficulty::Novice, Difficulty::Normal, Difficulty::Hard, Difficulty::Hardcore];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Novice => "Novice",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Hard",
            Difficulty::Hardcore => "Hardcore",
        }
    }

    /// A few words on the level, beside it in the settings.
    pub fn explanation(self) -> &'static str {
        match self {
            Difficulty::Novice => "Slower, more errors allowed",
            Difficulty::Normal => "The standard goals",
            Difficulty::Hard => "Faster, fewer errors",
            Difficulty::Hardcore => "Fails at the first wrong key",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn is_normal(&self) -> bool {
        *self == Difficulty::Normal
    }

    /// A speed asked at this level.
    pub fn speed(self, wpm: f64) -> f64 {
        wpm * REQUIREMENT[self.index()]
    }

    /// An accuracy asked at this level: the errors allowed divided by the factor.
    pub fn accuracy(self, percent: f64) -> f64 {
        if percent >= 100.0 {
            return percent;
        }
        100.0 - (100.0 - percent) / REQUIREMENT[self.index()]
    }

    /// One wrong key fails the exercise.
    pub fn one_error_fails(self) -> bool {
        self == Difficulty::Hardcore
    }
}

/// The level in play, set from the settings by [`follow`]: the goals are read in many places
/// that have no access to the progress.
static CURRENT: AtomicU8 = AtomicU8::new(Difficulty::Normal as u8);

pub fn current() -> Difficulty {
    Difficulty::ALL.get(CURRENT.load(Ordering::Relaxed) as usize).copied().unwrap_or_default()
}

pub fn set_current(difficulty: Difficulty) {
    CURRENT.store(difficulty as u8, Ordering::Relaxed);
}

/// Keeps [`current`] on the setting.
pub fn follow(progress: bevy::prelude::Res<crate::progress::Progress>) {
    use bevy::prelude::DetectChanges;
    if progress.is_changed() && current() != progress.difficulty {
        set_current(progress.difficulty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_keeps_the_requirements_and_the_others_scale_them() {
        assert_eq!(Difficulty::Normal.accuracy(95.0), 95.0);
        assert_eq!(Difficulty::Normal.speed(30.0), 30.0);
        assert!((Difficulty::Novice.accuracy(95.0) - 93.75).abs() < 1e-9);
        assert!((Difficulty::Novice.speed(30.0) - 24.0).abs() < 1e-9);
        assert!(Difficulty::Hard.accuracy(95.0) > 95.0 && Difficulty::Hardcore.accuracy(95.0) < 100.0);
        assert_eq!(Difficulty::Hardcore.accuracy(100.0), 100.0);
        assert!(Difficulty::Hardcore.one_error_fails() && !Difficulty::Hard.one_error_fails());
    }
}
