//! The text of the exercise: one node per character, colored by its Klavaro state.
use bevy::feathers::constants::fonts;
use bevy::feathers::theme::{ThemeBackgroundColor, ThemeBorderColor, ThemeTextColor, ThemedText};
use bevy::prelude::*;
use bevy::text::FontSource;

use crate::game::Exercise;
use crate::klavaro::UPSYM;
use crate::klavaro::tutor::CharState;
use crate::theme::tokens;
use crate::ui::PromptRoot;

pub const LINE_HEIGHT: f32 = 40.0;
const CHAR_WIDTH: f32 = 17.0;
const FONT_SIZE: f32 = 26.0;
/// The large text setting, in the same width.
const LARGE: f32 = 1.4;
/// The paragraphs are wrapped at this many characters.
const MAX_COLUMNS: usize = 56;
/// The room under a line for the meanings of its words, see [`crate::translate::gloss`].
const GLOSS_HEIGHT: f32 = 18.0;
const GLOSS_FONT_SIZE: f32 = 12.0;
/// The width of the lines of the text.
pub const TEXT_WIDTH: f32 = MAX_COLUMNS as f32 * CHAR_WIDTH;
/// The lines shown before and after the line of the cursor.
const LINES_BEFORE: usize = 1;
const LINES_AFTER: usize = 2;
/// The room above the first line of the text, under the stats.
pub const TEXT_TOP: f32 = 16.0;
/// At most this many lines after the one of the cursor, however much room there is.
const MAX_AFTER: usize = 8;
/// Two lines done stay above the one typed when this many lines fit.
const ROOM_FOR_TWO_DONE: usize = 6;

/// The height the text has, in logical pixels, between the stats and the keyboard: measured by
/// the ui each frame (0 before the first layout).
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub struct TextRoom(pub f32);

/// The height of a line of the text, with the meanings under it.
fn line_height(progress: &crate::progress::Progress) -> f32 {
    let gloss_room = if crate::translate::glosses_shown(progress) { GLOSS_HEIGHT } else { 0.0 };
    LINE_HEIGHT * if progress.large_text { LARGE } else { 1.0 } + gloss_room
}

/// The sizes of the text, for what is to line up with it (see `crate::translate`).
pub struct Metrics {
    pub font_size: f32,
    pub line_height: f32,
    pub char_width: f32,
    /// Added to the advance of the mono font (0.6 of its size) to make it a char width.
    pub letter_spacing: f32,
    pub columns: usize,
}

pub fn metrics(progress: &crate::progress::Progress) -> Metrics {
    let scale = if progress.large_text { LARGE } else { 1.0 };
    Metrics {
        font_size: FONT_SIZE * scale,
        line_height: LINE_HEIGHT * scale,
        char_width: CHAR_WIDTH * scale,
        letter_spacing: (CHAR_WIDTH - 0.6 * FONT_SIZE) * scale,
        columns: (MAX_COLUMNS as f32 / scale) as usize,
    }
}

/// The lines shown before and after the line of the cursor: as many as fit in the room left by
/// the keyboard (folded or not), two lines done above the one typed when there is room for them.
pub fn window(progress: &crate::progress::Progress, room: TextRoom) -> (usize, usize) {
    if progress.compact || room.0 <= 0.0 {
        return (LINES_BEFORE, LINES_AFTER);
    }
    let lines = (room.0 / line_height(progress)).floor() as usize;
    let before = if lines >= ROOM_FOR_TWO_DONE { 2 } else { LINES_BEFORE };
    (before, lines.saturating_sub(before + 1).clamp(LINES_AFTER, MAX_AFTER))
}

/// The lines done stay in place (they flash, they do not close), see [`crate::effects`].
pub fn keeps_done_lines(progress: &crate::progress::Progress, room: TextRoom) -> bool {
    window(progress, room).0 > LINES_BEFORE
}

/// The node of a character of the exercise, by its index in the text.
#[derive(Component)]
pub struct PromptChar(pub usize);

#[derive(Component)]
struct PromptLine;

#[derive(Resource, Default)]
pub struct PromptView {
    /// The nodes and the texts by the index in the text, `None` for the new lines.
    pub chars: Vec<Option<(Entity, Entity)>>,
    shown: Vec<CharState>,
    /// The visual lines with their first and last char index.
    lines: Vec<(Entity, usize, usize)>,
    cursor: Option<usize>,
    visible_line: Option<usize>,
}

impl PromptView {
    /// The visual lines: their node, their first and their end char index.
    pub fn lines(&self) -> &[(Entity, usize, usize)] {
        &self.lines
    }

    pub fn char_entity(&self, index: usize) -> Option<Entity> {
        self.chars.get(index).copied().flatten().map(|(node, _)| node)
    }
}

pub struct PromptPlugin;

/// The text built and updated: what draws on its characters comes after.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PromptSystems;

impl Plugin for PromptPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PromptView>()
            .init_resource::<TextRoom>()
            .add_systems(Update, (rebuild_prompt, update_prompt).chain().in_set(PromptSystems).after(crate::game::GameSystems));
    }
}

/// Wraps the paragraphs after a space, returns the char ranges of the visual lines.
pub fn wrap(text: &[char], max_columns: usize) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut last_space = None;
    for (i, c) in text.iter().enumerate() {
        if *c == '\n' {
            lines.push((start, i));
            start = i + 1;
            last_space = None;
            continue;
        }
        if *c == ' ' {
            last_space = Some(i);
        }
        if i + 1 - start > max_columns
            && let Some(space) = last_space
        {
            lines.push((start, space + 1));
            start = space + 1;
            last_space = None;
        }
    }
    if start < text.len() {
        lines.push((start, text.len()));
    }
    lines
}

fn state_tokens(state: CharState) -> (bevy::feathers::theme::ThemeToken, bevy::feathers::theme::ThemeToken) {
    match state {
        CharState::Untouched => (tokens::CHAR_PENDING, tokens::TRANSPARENT),
        CharState::Correct => (tokens::CHAR_CORRECT, tokens::TRANSPARENT),
        CharState::Wrong => (tokens::CHAR_WRONG, tokens::CHAR_WRONG_BG),
        CharState::Retouched => (tokens::CHAR_RETOUCHED, tokens::TRANSPARENT),
        // Passed over with the arrows: left as it was.
        CharState::Skipped => (tokens::CHAR_PENDING, tokens::TRANSPARENT),
    }
}

fn rebuild_prompt(
    exercise: Res<Exercise>,
    mut view: ResMut<PromptView>,
    mut roots: Query<(Entity, &mut Node), With<PromptRoot>>,
    asset_server: Res<AssetServer>,
    progress: Res<crate::progress::Progress>,
    room: Res<TextRoom>,
    mut commands: Commands,
    mut built: Local<Option<(u64, bool, bool)>>,
) {
    let Ok((root, mut root_node)) = roots.single_mut() else {
        return;
    };
    // A new exercise has a new text, the large text other sizes.
    let large = progress.large_text;
    let glosses = crate::translate::glosses_shown(&progress);
    if *built == Some((exercise.id, large, glosses)) {
        return;
    }
    *built = Some((exercise.id, large, glosses));
    let scale = if large { LARGE } else { 1.0 };
    let (line_height, char_width) = (LINE_HEIGHT * scale, CHAR_WIDTH * scale);
    let gloss_room = if glosses { GLOSS_HEIGHT } else { 0.0 };
    let max_columns = (MAX_COLUMNS as f32 / scale) as usize;
    commands.entity(root).despawn_children();
    let text = &exercise.tutor.text;
    let font = TextFont {
        font: FontSource::Handle(asset_server.load(fonts::MONO)),
        font_size: FontSize::Px(FONT_SIZE * scale),
        ..default()
    };
    *view = PromptView {
        chars: vec![None; text.len()],
        shown: vec![CharState::Untouched; text.len()],
        visible_line: Some(0),
        ..default()
    };
    let lines = wrap(text, max_columns);
    // As wide as the widest line of the whole text, not of the lines shown: centered by its width,
    // the text would move sideways each time a longer or shorter line scrolls in or out.
    let widest = lines.iter().map(|&(start, end)| text[start..end].iter().filter(|c| **c != '\n').count()).max().unwrap_or(0);
    root_node.min_width = px(widest as f32 * char_width);
    for (start, end) in lines {
        // The nodes of this frame can not be queried yet, the first lines are visible already.
        let visible = view.lines.len() <= window(&progress, *room).1;
        let line = commands
            .spawn((
                Node {
                    display: if visible { Display::Flex } else { Display::None },
                    flex_direction: FlexDirection::Row,
                    height: px(line_height + gloss_room),
                    ..default()
                },
                PromptLine,
                ChildOf(root),
            ))
            .id();
        view.lines.push((line, start, end));
        if glosses {
            spawn_glosses(&mut commands, line, &text[start..end], line_height, char_width, &font);
        }
        for (i, c) in text.iter().enumerate().take(end).skip(start) {
            if *c == '\n' {
                continue;
            }
            let shown = if *c == UPSYM { '¶' } else { *c };
            let node = commands
                .spawn((
                    Node {
                        width: px(char_width),
                        height: px(line_height - 4.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::bottom(px(3)),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    ThemeBackgroundColor(tokens::TRANSPARENT),
                    ThemeBorderColor(tokens::TRANSPARENT),
                    UiTransform::default(),
                    PromptChar(i),
                    ChildOf(line),
                ))
                .id();
            marker_pen(&mut commands, node, i);
            let text = commands
                .spawn((
                    Text::new(shown.to_string()),
                    font.clone(),
                    ThemedText,
                    ThemeTextColor(tokens::CHAR_PENDING),
                    ChildOf(node),
                ))
                .id();
            view.chars[i] = Some((node, text));
        }
    }
}

/// The marker pen on a character, see [`crate::vocab`]: pressed, dragged over, released.
fn marker_pen(commands: &mut Commands, node: Entity, i: usize) {
    use crate::vocab::Marker;
    use bevy::picking::events::{PointerDragEnd, PointerDragEnter, PointerPress, PointerRelease};
    use bevy::picking::pointer::PointerButton;
    commands
        .entity(node)
        .observe(move |press: On<PointerPress>, mut markers: MessageWriter<Marker>| {
            if press.button == PointerButton::Primary {
                markers.write(Marker::Press(i));
            }
        })
        .observe(move |drag: On<PointerDragEnter>, mut markers: MessageWriter<Marker>| {
            if drag.button == PointerButton::Primary {
                markers.write(Marker::Over(i));
            }
        })
        .observe(move |release: On<PointerRelease>, mut markers: MessageWriter<Marker>| {
            if release.button == PointerButton::Primary {
                markers.write(Marker::Release);
            }
        })
        .observe(move |end: On<PointerDragEnd>, mut markers: MessageWriter<Marker>| {
            if end.button == PointerButton::Primary {
                markers.write(Marker::Release);
            }
        });
}

/// The meanings of the words of a line under them, dim and small, as long as the word and its
/// space.
fn spawn_glosses(commands: &mut Commands, line: Entity, chars: &[char], line_height: f32, char_width: f32, font: &TextFont) {
    let mut words: Vec<(usize, String)> = Vec::new();
    for (i, c) in chars.iter().enumerate() {
        if c.is_alphabetic() || (*c == '\'' && words.last().is_some_and(|(s, w)| s + w.chars().count() == i)) {
            match words.last_mut() {
                Some((start, word)) if *start + word.chars().count() == i => word.push(*c),
                _ => words.push((i, c.to_string())),
            }
        }
    }
    let font = TextFont { font_size: FontSize::Px(GLOSS_FONT_SIZE), ..font.clone() };
    for (start, word) in words {
        let Some(gloss) = crate::translate::gloss(&word) else {
            continue;
        };
        // The mono font is about 0.6 of its size wide; a character of room left before the next one.
        let fits = ((((word.chars().count() + 1) as f32 * char_width) / (GLOSS_FONT_SIZE * 0.6)) as usize).saturating_sub(1);
        let shown: String = if gloss.chars().count() > fits { gloss.chars().take(fits.saturating_sub(1)).chain(['…']).collect() } else { gloss.to_string() };
        commands.spawn((
            Text::new(shown),
            font.clone(),
            ThemedText,
            ThemeTextColor(tokens::CHAR_PENDING),
            Node { position_type: PositionType::Absolute, left: px(start as f32 * char_width), top: px(line_height - 6.0), ..default() },
            Pickable::IGNORE,
            ChildOf(line),
        ));
    }
}

/// The line of a character, the last one for what is after the text.
fn line_of(lines: &[(Entity, usize, usize)], index: usize) -> usize {
    lines.iter().position(|(_, start, end)| (*start..*end).contains(&index)).unwrap_or(lines.len().saturating_sub(1))
}

/// The line to show the others around: the one of the cursor, or while there are errors to
/// erase the one of the first of them, a wrong key at the end of a line must not scroll it away.
/// Typing on and on past the lines shown, the cursor stays on the screen.
fn shown_line(lines: &[(Entity, usize, usize)], tutor: &crate::klavaro::tutor::Tutor, after: usize) -> usize {
    let cursor = line_of(lines, tutor.cursor);
    match tutor.first_to_erase() {
        Some(wrong) => line_of(lines, wrong).max(cursor.saturating_sub(after)),
        None => cursor,
    }
}

fn update_prompt(
    exercise: Res<Exercise>,
    progress: Res<crate::progress::Progress>,
    mut view: ResMut<PromptView>,
    mut nodes: Query<&mut Node, With<PromptLine>>,
    room: Res<TextRoom>,
    mut shown_window: Local<(usize, usize)>,
    mut commands: Commands,
) {
    let tutor = &exercise.tutor;
    if view.shown.len() != tutor.states.len() {
        return;
    }
    for (i, state) in tutor.states.iter().enumerate() {
        if view.shown[i] == *state {
            continue;
        }
        view.shown[i] = *state;
        if let Some((node, text)) = view.chars[i] {
            let (text_token, bg_token) = state_tokens(*state);
            commands.entity(text).insert(ThemeTextColor(text_token));
            commands.entity(node).insert(ThemeBackgroundColor(bg_token));
        }
    }
    let cursor = (tutor.query != crate::klavaro::tutor::Query::End).then_some(tutor.cursor);
    if view.cursor != cursor {
        if let Some(old) = view.cursor.and_then(|c| view.char_entity(c)) {
            commands.entity(old).insert(ThemeBorderColor(tokens::TRANSPARENT));
        }
        if let Some(new) = cursor.and_then(|c| view.char_entity(c)) {
            commands.entity(new).insert(ThemeBorderColor(tokens::CURSOR));
        }
        view.cursor = cursor;
    }
    let (before, after) = window(&progress, *room);
    if *shown_window != (before, after) {
        *shown_window = (before, after);
        view.visible_line = None;
        // The lines closed by a clean paragraph come back to be read, see `crate::effects`.
        if before > LINES_BEFORE {
            let height = line_height(&progress);
            for (entity, _, _) in &view.lines {
                if let Ok(mut node) = nodes.get_mut(*entity) {
                    node.height = px(height);
                }
            }
        }
    }
    let line = shown_line(&view.lines, tutor, after);
    if view.visible_line != Some(line) {
        view.visible_line = Some(line);
        for (i, (entity, _, _)) in view.lines.iter().enumerate() {
            if let Ok(mut node) = nodes.get_mut(*entity) {
                let visible = i + before >= line && i <= line + after;
                node.display = if visible { Display::Flex } else { Display::None };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_wait_for_the_errors() {
        use crate::klavaro::BACKSPACE;
        use crate::klavaro::accuracy::Accuracy;
        use crate::klavaro::tutor::Tutor;
        let text = "fj\u{b6}\n".repeat(6);
        let mut tutor = Tutor::new(&text);
        let lines: Vec<(Entity, usize, usize)> =
            wrap(&tutor.text, MAX_COLUMNS).into_iter().map(|(start, end)| (Entity::PLACEHOLDER, start, end)).collect();
        let grid = crate::klavaro::KbdGrid::qwerty_us();
        let mut accur = Accuracy::default();
        let mut t = 0.0;
        let mut press = |tutor: &mut Tutor, keys: &str| {
            for c in keys.chars() {
                t += 0.2;
                tutor.process_touch(c, t, &mut accur, &grid);
            }
        };
        press(&mut tutor, "fj\u{b6}fj");
        assert_eq!(shown_line(&lines, &tutor, LINES_AFTER), 1);
        // Space instead of Enter on the second line: the view stays there.
        press(&mut tutor, " ");
        assert_eq!(line_of(&lines, tutor.cursor), 2);
        assert_eq!(shown_line(&lines, &tutor, LINES_AFTER), 1);
        // Typing on past the lines shown, the cursor stays visible.
        press(&mut tutor, "xxxxxxxxx");
        assert_eq!(line_of(&lines, tutor.cursor), 5);
        assert_eq!(shown_line(&lines, &tutor, LINES_AFTER), 3);
        // Everything erased, back to the line of the cursor.
        press(&mut tutor, &BACKSPACE.to_string().repeat(10));
        assert_eq!(tutor.retro_pos, 0);
        assert_eq!(shown_line(&lines, &tutor, LINES_AFTER), 1);
    }

    #[test]
    fn wrap_after_spaces() {
        let text: Vec<char> = format!("{}¶\nab cd¶\n", "word ".repeat(20)).chars().collect();
        let lines = wrap(&text, MAX_COLUMNS);
        assert!(lines.iter().all(|(s, e)| e - s <= MAX_COLUMNS + 1));
        assert_eq!(lines.last().map(|(s, e)| text[*s..*e].iter().collect::<String>()), Some("ab cd¶".into()));
        // Every char but the new lines is on a line.
        let covered: usize = lines.iter().map(|(s, e)| e - s).sum();
        assert_eq!(covered + 2, text.len());
    }
}
