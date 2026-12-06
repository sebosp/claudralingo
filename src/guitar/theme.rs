//! The colors of the guitar screens: claudralingo's theme, read into a palette the screens
//! take their colors from (see [`crate::guitar::ui::colors`]). The fretboard keeps its wood and
//! the fingers wear the colors of the touch typing's fingers, so a finger looks the same everywhere.
use std::sync::RwLock;

use bevy::feathers::theme::UiTheme;
use bevy::feathers::tokens as feathers_tokens;
use bevy::prelude::Color;

use crate::theme::tokens;

/// The colors of the screens, see [`crate::guitar::ui::colors`] for their use.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub button: Color,
    pub button_hover: Color,
    pub selected: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub ok: Color,
    pub bad: Color,
    pub reveal: Color,
    pub locked: Color,
    /// The notes played: right, right after a slip or off the beat; missed is `bad`. The colors
    /// of the characters typed in the touch typing.
    pub correct: Color,
    pub retouched: Color,
    /// One, two and three stars: Good, Great and Legendary, the grades of claudralingo.
    pub grades: [Color; 3],
    /// The fingers of the fretting hand, open string, index, middle, ring, pinky: the colors of
    /// the same fingers in the touch typing (`tokens::FINGERS`), one finger one color everywhere.
    pub fingers: [Color; 5],
}

const fn hex(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Before the theme is read: the dark theme of claudralingo.
const DARK: Palette = Palette {
    bg: hex(0x0c1120),
    panel: hex(0x0c1120),
    button: hex(0x131a2e),
    button_hover: hex(0x1b2542),
    selected: hex(0x00e5ff),
    text: hex(0xedf0fa),
    dim: hex(0x8a93b3),
    accent: hex(0x4fd8ff),
    ok: hex(0x22ff88),
    bad: hex(0xff1f4c),
    reveal: hex(0x00e5ff),
    locked: hex(0x1b2542),
    correct: hex(0x22ff88),
    retouched: hex(0xffb200),
    grades: [hex(0x22ff88), hex(0xffd34d), hex(0x8f7dff)],
    fingers: [hex(0x8a93b3), hex(0xc98500), hex(0x199e70), hex(0xd95926), hex(0x3987e5)],
};

/// The palette of claudralingo's theme in use.
pub fn of_theme(theme: &UiTheme) -> Palette {
    let c = |token| theme.color(token);
    Palette {
        bg: c(&feathers_tokens::WINDOW_BG),
        panel: c(&tokens::KEYBOARD_CASE),
        button: c(&feathers_tokens::BUTTON_BG),
        button_hover: c(&feathers_tokens::BUTTON_BG_HOVER),
        selected: c(&feathers_tokens::BUTTON_PRIMARY_BG),
        text: c(&feathers_tokens::TEXT_MAIN),
        dim: c(&feathers_tokens::TEXT_DIM),
        accent: c(&tokens::HEADING),
        ok: c(&tokens::GRADE_GOOD),
        bad: c(&tokens::CHAR_WRONG),
        reveal: c(&tokens::CURSOR),
        locked: c(&tokens::PROGRESS_TRACK),
        correct: c(&tokens::CHAR_CORRECT),
        retouched: c(&tokens::CHAR_RETOUCHED),
        grades: [c(&tokens::GRADE_GOOD), c(&tokens::GRADE_GREAT), c(&tokens::GRADE_LEGENDARY)],
        // Klavaro's numbers of the left hand: 4 the index to 1 the pinky; 0 the gray of the base
        // layer for an open string.
        fingers: [c(&tokens::FINGERS[0]), c(&tokens::FINGERS[4]), c(&tokens::FINGERS[3]), c(&tokens::FINGERS[2]), c(&tokens::FINGERS[1])],
    }
}

/// The palette in use: read by the color functions everywhere, set by
/// [`crate::guitar::ui`] when the theme changes.
static CURRENT: RwLock<Palette> = RwLock::new(DARK);

pub fn set(palette: Palette) {
    if let Ok(mut current) = CURRENT.write() {
        *current = palette;
    }
}

pub fn current() -> Palette {
    CURRENT.read().map(|p| *p).unwrap_or(DARK)
}

/// A theme with a light background: the marks on it need darker steps.
pub fn is_light() -> bool {
    let l = current().bg.to_linear();
    0.2126 * l.red + 0.7152 * l.green + 0.0722 * l.blue > 0.4
}

/// White or black, the one that reads best on a background.
pub fn text_on(background: Color) -> Color {
    let l = background.to_linear();
    let luminance = 0.2126 * l.red + 0.7152 * l.green + 0.0722 * l.blue;
    if luminance > 0.36 { Color::srgb(0.08, 0.08, 0.10) } else { Color::WHITE }
}
