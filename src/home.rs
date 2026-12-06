//! The main menu: a column in the middle of the window, a row per subject, the stats and the
//! settings as icons at the top right, the rows share the height and a tap on a phone goes in. A subject
//! shows its craft (keys in the colors of their fingers, two hanzi, a word in Spencerian
//! script), its points (a lesson Good 1, Great 2, Legendary 3) and a bar in three parts, one per
//! grade, each filling like a vial with the lessons that reached it; the settings and the stats
//! their icon. The touch typing and the hanzi rows end with a second card, their game of
//! Survivor (see [`crate::survivor`]): its hero, its best time and the same bar, filled by the
//! best time to the grades' times. It opens at the start and with the house of the toolbar, see
//! [`crate::ui::Panel::Home`]; the settings and the stats opened from it come back to it.
use bevy::asset::RenderAssetUsages;
use bevy::feathers::theme::{ThemeBackgroundColor, UiTheme};
use bevy::feathers::tokens as feathers_tokens;
use bevy::picking::events::{PointerOut, PointerOver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::game::{ActiveLayout, Grid, NewExercise};
use crate::lessons::Grade;
use crate::progress::{ExerciseMode, Progress, Subject};
use crate::theme::tokens;
use crate::ui::Panel;

#[derive(Component, Default, Clone)]
pub struct HomeOverlay;

/// The stats and settings buttons at the top right, items of the menu's ring (see `fill_home`).
#[derive(Component, Default, Clone)]
struct HomeCog;

/// The column of the rows.
#[derive(Component, Default, Clone)]
struct HomeColumn;

/// A row of the main menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    Subject(Subject),
    Survivor(crate::survivor::Kind),
    /// The game of the marked words beside the translation, see [`crate::matching`].
    Match,
    /// The guitar mode, see [`crate::guitar`].
    Guitar,
}

/// The game of Survivor of a subject, its card beside the subject's.
fn survivor_of(subject: Subject) -> Option<crate::survivor::Kind> {
    match subject {
        Subject::Typing => Some(crate::survivor::Kind::Typing),
        Subject::Hanzi => Some(crate::survivor::Kind::Hanzi),
        Subject::Translation | Subject::Penmanship => None,
    }
}

/// A panel opened from the main menu: closed, the main menu comes back.
#[derive(Resource, Default)]
struct FromHome(Option<Panel>);

/// The card chosen last, the ring starts on it when the main menu comes back; the subject of
/// the last exercise at first.
#[derive(Resource, Default)]
struct LastEntry(Option<Entry>);

/// The word of the penmanship card, in the small letters of the course.
const SCRIPT_WORD: &str = "write";

/// The levels of the words of Match that fill its vials: Good, Great, Legendary (known).
const MATCH_LEVELS: [u8; 3] = [1, 3, crate::vocab::KNOWN];

/// The keys of the touch typing card: the left hand on the home row, a finger each.
const HOME_KEYS: [char; 4] = ['a', 's', 'd', 'f'];

/// The image of the word in script, drawn once.
#[derive(Resource, Default)]
struct ScriptImage(Option<Handle<Image>>);

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScriptImage>()
            .init_resource::<SecondEscape>()
            .init_resource::<FromHome>()
            .init_resource::<LastEntry>()
            .add_systems(Startup, open_at_start)
            .add_systems(Update, (back_home, show_home, fill_home, quit_on_double_escape, show_escape_hint).chain().after(crate::game::GameSystems));
    }
}

/// The overlay of the main menu, filled when it opens.
pub fn overlay() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            display: Display::None,
            justify_content: JustifyContent::Center,
            // The top leaves the cog its room, the height of the toolbar of the lessons.
            padding: UiRect::new(px(16), px(16), px(52), px(16)),
            overflow: Overflow::clip(),
        }
        ThemeBackgroundColor(feathers_tokens::WINDOW_BG)
        GlobalZIndex(45)
        HomeOverlay
        Children [
            // The stats and the settings, icons at the top right as in the toolbar of the
            // lessons; the arrows reach them from the top row.
            Node {
                position_type: PositionType::Absolute,
                top: px(8),
                right: px(8),
                column_gap: px(8),
            }
            Children [
                @bevy::feathers::controls::FeathersButton {
                    @caption: bsn! { @crate::icons::icon(crate::icons::Icon::Stats) }
                }
                crate::ui::Tooltip({"Stats"})
                HomeCog
                on(open_stats)
                on(choose_stats)
                --
                @bevy::feathers::controls::FeathersButton {
                    @caption: bsn! { @crate::icons::icon(crate::icons::Icon::Settings) }
                }
                crate::ui::Tooltip({"Settings"})
                HomeCog
                on(open_settings)
                on(choose_settings)
            ]
            --
            Node {
                width: percent(100),
                max_width: px(1000),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
            }
            HomeColumn
        ]
    }
}

/// A first Esc that waits for a second one: on the main menu it quits, in a lesson it leaves the
/// lesson. One Esc by mistake does nothing but show the hint.
#[derive(Resource, Default)]
pub struct SecondEscape {
    /// When the first Esc came, in the seconds of `Time<Real>`, and what the second one does.
    first: Option<(f64, &'static str)>,
}

impl SecondEscape {
    /// An Esc pressed at `now`: true when it is the second one, the action is done; the first one
    /// shows "Press Esc again to {action}".
    pub fn pressed(&mut self, now: f64, action: &'static str) -> bool {
        if self.first.is_some_and(|(at, a)| a == action && now - at <= ESCAPE_SECONDS) {
            self.first = None;
            return true;
        }
        self.first = Some((now, action));
        false
    }

    pub fn clear(&mut self) {
        self.first = None;
    }
}

/// The hint of the second Esc, over every screen.
pub fn escape_hint() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(24),
            justify_content: JustifyContent::Center,
            display: Display::None,
        }
        Pickable::IGNORE
        GlobalZIndex(500)
        EscapeHint
        Children [
            Node {
                padding: UiRect::axes(px(14), px(6)),
                border_radius: BorderRadius::all(px(8)),
            }
            ThemeBackgroundColor(feathers_tokens::BUTTON_BG)
            Children [ @bevy::feathers::display::label("") EscapeHintText ]
        ]
    }
}

#[derive(Component, Default, Clone)]
struct EscapeHint;

#[derive(Component, Default, Clone)]
struct EscapeHintText;

/// The time a second Esc counts.
const ESCAPE_SECONDS: f64 = 1.5;

/// Esc twice in a row on the main menu quits; the first one says so. Not the Esc that came to
/// the main menu from the lesson list, nor in the browser, whose tab stays.
fn quit_on_double_escape(
    keys: Res<ButtonInput<KeyCode>>,
    panel: Res<Panel>,
    time: Res<Time<Real>>,
    mut second: ResMut<SecondEscape>,
    mut exit: MessageWriter<AppExit>,
) {
    if !cfg!(target_arch = "wasm32") && *panel == Panel::Home && !panel.is_changed() && keys.just_pressed(KeyCode::Escape) {
        if second.pressed(time.elapsed_secs_f64(), "quit") {
            exit.write(AppExit::Success);
        }
    }
}

/// Shows the hint while a second Esc would count, hides it after.
fn show_escape_hint(
    time: Res<Time<Real>>,
    mut second: ResMut<SecondEscape>,
    mut hints: Query<&mut Node, With<EscapeHint>>,
    mut texts: Query<&mut Text, With<EscapeHintText>>,
) {
    if second.first.is_some_and(|(at, _)| time.elapsed_secs_f64() - at > ESCAPE_SECONDS) {
        second.first = None;
    }
    let display = if second.first.is_some() { Display::Flex } else { Display::None };
    for mut hint in &mut hints {
        if hint.display != display {
            hint.display = display;
        }
    }
    if let Some((_, action)) = second.first {
        let wanted = format!("Press Esc again to {action}");
        for mut text in &mut texts {
            if text.0 != wanted {
                text.0 = wanted.clone();
            }
        }
    }
}

/// The cog of the main menu: the settings on their General tab, closed the main menu again.
fn open_settings(_: On<bevy::ui_widgets::Activate>, mut panel: ResMut<Panel>, mut from: ResMut<FromHome>, mut tab: ResMut<crate::ui::SettingsTab>, mut focus: ResMut<bevy::input_focus::InputFocus>) {
    *tab = crate::ui::SettingsTab::General;
    *panel = Panel::Settings;
    from.0 = Some(Panel::Settings);
    focus.clear();
}

/// The bars of the main menu: the stats of the subject of the last exercise.
fn open_stats(_: On<bevy::ui_widgets::Activate>, mut panel: ResMut<Panel>, mut from: ResMut<FromHome>, mut focus: ResMut<bevy::input_focus::InputFocus>) {
    *panel = Panel::Stats;
    from.0 = Some(Panel::Stats);
    focus.clear();
}

/// Enter on the bars, the ring on them.
fn choose_stats(_: On<crate::nav::Chosen>, mut panel: ResMut<Panel>, mut from: ResMut<FromHome>) {
    *panel = Panel::Stats;
    from.0 = Some(Panel::Stats);
}

/// Enter on the cog, the ring on it.
fn choose_settings(_: On<crate::nav::Chosen>, mut panel: ResMut<Panel>, mut from: ResMut<FromHome>, mut tab: ResMut<crate::ui::SettingsTab>) {
    *tab = crate::ui::SettingsTab::General;
    *panel = Panel::Settings;
    from.0 = Some(Panel::Settings);
}

/// The settings or the stats opened from the main menu, once closed: the main menu again.
fn back_home(mut panel: ResMut<Panel>, mut from: ResMut<FromHome>) {
    if !panel.is_changed() {
        return;
    }
    match from.0 {
        Some(_) if *panel == Panel::None => {
            from.0 = None;
            *panel = Panel::Home;
        }
        // Another panel took its place, F1 for one.
        Some(opened) if *panel != opened => from.0 = None,
        _ => {}
    }
}

fn open_at_start(mut panel: ResMut<Panel>) {
    *panel = Panel::Home;
}

/// The main menu while it is the panel, and while the guitar it opened is not built yet: the
/// guitar's screen comes a frame later, the lesson under the menu (a hanzi box) showed for that
/// frame (2026-11-19).
///
/// The settings and the statistics opened from the main menu show over it, not over the lesson
/// of the last session: a hanzi box came up behind the settings of the guitar (2026-11-19).
fn show_home(
    panel: Res<Panel>,
    from: Res<FromHome>,
    guitar: Res<State<crate::guitar::ui::Screen>>,
    mut overlays: Query<&mut Node, With<HomeOverlay>>,
) {
    if !panel.is_changed() && !guitar.is_changed() && !from.is_changed() {
        return;
    }
    let opening_guitar = *panel == Panel::Guitar && *guitar.get() == crate::guitar::ui::Screen::Away;
    let over_home = from.0 == Some(*panel);
    for mut node in &mut overlays {
        let display = if *panel == Panel::Home || opening_guitar || over_home { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// The subject a card leads to: the last exercise of the touch typing, the hanzi, the penmanship.
fn enter(progress: &mut Progress, subject: Subject) {
    progress.words_of = None;
    progress.mode = match subject {
        // A typing mode saved before the translation had its card goes to the basic course.
        Subject::Typing if progress.typing_mode.subject() == Subject::Typing => progress.typing_mode,
        Subject::Typing => ExerciseMode::Basic,
        Subject::Translation if progress.translation_mode.subject() == Subject::Translation => progress.translation_mode,
        Subject::Translation => ExerciseMode::Book,
        Subject::Hanzi => ExerciseMode::Hanzi,
        Subject::Penmanship => ExerciseMode::Penmanship,
    };
}

#[allow(clippy::too_many_arguments)]
fn fill_home(
    panel: Res<Panel>,
    progress: Res<Progress>,
    grid: Res<Grid>,
    layout: Res<ActiveLayout>,
    hanzi: Res<crate::hanzi::data::HanziData>,
    hanzi_font: Res<crate::hanzi::HanziFont>,
    theme: Res<UiTheme>,
    asset_server: Res<AssetServer>,
    mut script: ResMut<ScriptImage>,
    heroes: Res<crate::survivor::Heroes>,
    (guitar_settings, guitar_progress, guitar_fonts): (
        Res<crate::guitar::settings::Settings>,
        Res<crate::guitar::progress::Progress>,
        Res<crate::guitar::ui::Fonts>,
    ),
    mut images: ResMut<Assets<Image>>,
    overlays: Query<Entity, With<HomeColumn>>,
    cogs: Query<Entity, (With<HomeCog>, Without<crate::nav::NavItem>)>,
    (last_entry, vocab): (Res<LastEntry>, Option<Res<crate::vocab::Vocab>>),
    mut commands: Commands,
) {
    if *panel != Panel::Home || !(panel.is_changed() || theme.is_changed()) {
        return;
    }
    for cog in &cogs {
        commands.entity(cog).insert((crate::nav::NavItem(Panel::Home), crate::nav::NavBar, crate::nav::ring(None)));
    }
    let script = script.0.get_or_insert_with(|| images.add(script_image(SCRIPT_WORD))).clone();
    let font = |bold: bool, size: f32| TextFont {
        font: bevy::text::FontSource::Handle(asset_server.load(if bold {
            bevy::feathers::constants::fonts::BOLD
        } else {
            bevy::feathers::constants::fonts::REGULAR
        })),
        font_size: FontSize::Px(size),
        ..default()
    };
    // The rows, each with its cards: a subject and its game of Survivor share one.
    let rows: Vec<Vec<Entry>> = Subject::ALL
        .into_iter()
        .map(|s| {
            let game = match s {
                Subject::Translation => Some(Entry::Match),
                _ => survivor_of(s).map(Entry::Survivor),
            };
            std::iter::once(Entry::Subject(s)).chain(game).collect()
        })
        .chain([vec![Entry::Guitar]])
        .collect();
    // The ring starts on the card chosen last, a subject is the one of the last exercise.
    let start = match last_entry.0 {
        // The guitar has no exercise mode of its own: a flag remembers it across starts.
        None if progress.last_guitar => Entry::Guitar,
        Some(Entry::Subject(_)) | None => Entry::Subject(progress.mode.subject()),
        Some(entry) => entry,
    };
    for root in &overlays {
        commands.entity(root).despawn_children();
        for cards in &rows {
            let grow = 1.0;
            let line = commands
                .spawn((
                    Node { flex_grow: grow, flex_basis: px(0), min_height: px(64), flex_direction: FlexDirection::Row, column_gap: px(12), ..default() },
                    Pickable::IGNORE,
                    ChildOf(root),
                ))
                .id();
        for &entry in cards {
            let rest = theme.color(&tokens::KEY_BORDER);
            // A game: the smaller card at the right.
            let (grow, gap) = if matches!(entry, Entry::Survivor(_) | Entry::Match) { (0.62, 14.0) } else { (1.0, 24.0) };
            let row = commands
                .spawn((
                    Node {
                        flex_grow: grow,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(gap),
                        padding: UiRect::axes(px(gap), px(8)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(14)),
                        ..default()
                    },
                    BackgroundColor(theme.color(&tokens::KEY_BG)),
                    BorderColor::all(rest),
                    crate::nav::NavItem(Panel::Home),
                    crate::nav::ring(None),
                    ChildOf(line),
                ))
                .id();
            if entry == start {
                crate::nav::start_on(&mut commands, row);
            }
            let hover = theme.color(&tokens::CURSOR);
            commands
                .entity(row)
                .observe(move |_: On<PointerOver>, mut borders: Query<&mut BorderColor>| {
                    if let Ok(mut border) = borders.get_mut(row) {
                        *border = BorderColor::all(hover);
                    }
                })
                .observe(move |_: On<PointerOut>, mut borders: Query<&mut BorderColor>| {
                    if let Ok(mut border) = borders.get_mut(row) {
                        *border = BorderColor::all(rest);
                    }
                })
                .observe(crate::nav::click_chooses)
                .observe(
                    move |_: On<crate::nav::Chosen>,
                          mut last: ResMut<LastEntry>,
                          mut progress: ResMut<Progress>,
                          mut panel: ResMut<Panel>,
                          mut new_exercise: MessageWriter<NewExercise>,
                          mut starts: MessageWriter<crate::survivor::StartSurvivor>,
                          mut matches: MessageWriter<crate::matching::StartMatch>| {
                        last.0 = Some(entry);
                        match entry {
                            Entry::Match => {
                                progress.last_guitar = false;
                                enter(&mut progress, Subject::Translation);
                                progress.save();
                                matches.write(crate::matching::StartMatch);
                            }
                            Entry::Survivor(kind) => {
                                starts.write(crate::survivor::StartSurvivor(kind));
                            }
                            Entry::Guitar => {
                                progress.last_guitar = true;
                                progress.save();
                                *panel = Panel::Guitar;
                            }
                            Entry::Subject(subject) => {
                                progress.last_guitar = false;
                                enter(&mut progress, subject);
                                progress.save();
                                new_exercise.write_default();
                                // The lesson list of the subject first, Esc comes back here.
                                *panel = Panel::Lessons;
                            }
                        }
                    },
                );
            // The craft or the icon, in a box of its own at the left.
            let emblem_width = if matches!(entry, Entry::Survivor(_) | Entry::Match) { 84.0 } else { EMBLEM_WIDTH };
            let emblem = commands
                .spawn((
                    Node { width: px(emblem_width), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: px(5), ..default() },
                    Pickable::IGNORE,
                    ChildOf(row),
                ))
                .id();
            match entry {
                Entry::Subject(Subject::Typing) => {
                    for c in HOME_KEYS {
                        crate::ui::spawn_keycap(&mut commands, emblem, c, &layout.0, &theme, &asset_server, 1.7);
                    }
                }
                Entry::Subject(Subject::Hanzi) => {
                    commands.spawn((
                        Text::new("汉字"),
                        TextFont { font: bevy::text::FontSource::Handle(hanzi_font.0.clone()), font_size: FontSize::Px(56.0), ..default() },
                        TextColor(theme.color(&feathers_tokens::TEXT_MAIN)),
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
                Entry::Subject(Subject::Penmanship) => {
                    commands.spawn((
                        Node { width: px(EMBLEM_WIDTH), height: px(EMBLEM_WIDTH * SCRIPT_SIZE.1 as f32 / SCRIPT_SIZE.0 as f32), ..default() },
                        ImageNode { image: script.clone(), color: theme.color(&feathers_tokens::TEXT_MAIN), ..default() },
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
                Entry::Survivor(kind) => {
                    let (image, tint) = match kind {
                        crate::survivor::Kind::Typing => (heroes.marine.clone(), Color::WHITE),
                        crate::survivor::Kind::Hanzi => (heroes.warrior.clone(), theme.color(&feathers_tokens::TEXT_MAIN)),
                    };
                    commands.spawn((
                        Node { width: px(84), height: px(84), ..default() },
                        ImageNode { image, color: tint, ..default() },
                        UiTransform { rotation: Rot2::degrees(-30.0), ..default() },
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
                Entry::Guitar => {
                    commands.spawn((
                        Text::new("\u{1d11e}"),
                        guitar_fonts.music(64.0),
                        TextColor(theme.color(&feathers_tokens::TEXT_MAIN)),
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
                Entry::Subject(Subject::Translation) => {
                    commands.spawn((
                        Node { width: px(88), height: px(88), ..default() },
                        ImageNode::default(),
                        crate::icons::IconNode(crate::icons::Icon::Book),
                        crate::icons::IconTint(feathers_tokens::TEXT_MAIN),
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
                Entry::Match => {
                    commands.spawn((
                        Node { width: px(64), height: px(64), ..default() },
                        ImageNode::default(),
                        crate::icons::IconNode(crate::icons::Icon::Match),
                        crate::icons::IconTint(feathers_tokens::TEXT_MAIN),
                        Pickable::IGNORE,
                        ChildOf(emblem),
                    ));
                }
            }
            let text = commands
                .spawn((Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }, Pickable::IGNORE, ChildOf(row)))
                .id();
            let name = match entry {
                Entry::Subject(subject) => subject.name(),
                Entry::Survivor(_) => "Survivor",
                Entry::Match => "Match",
                Entry::Guitar => "Guitar",
            };
            commands.spawn((Text::new(name), font(true, 26.0), TextColor(theme.color(&feathers_tokens::TEXT_MAIN)), Pickable::IGNORE, ChildOf(text)));
            if entry == Entry::Match {
                // The levels of the marked words: a vial per grade, Legendary the words known.
                let levels: Vec<u8> = vocab.as_ref().map(|v| v.words.iter().map(|w| w.level).collect()).unwrap_or_default();
                let known = levels.iter().filter(|l| **l >= crate::vocab::KNOWN).count();
                commands.spawn((
                    Text::new(format!("{known}/{} words known.", levels.len())),
                    font(false, 15.0),
                    TextColor(theme.color(&feathers_tokens::TEXT_DIM)),
                    Pickable::IGNORE,
                    ChildOf(text),
                ));
                let shares = MATCH_LEVELS.map(|level| if levels.is_empty() { 0.0 } else { levels.iter().filter(|l| **l >= level).count() as f32 / levels.len() as f32 });
                spawn_vials(&mut commands, text, shares, &theme);
            } else if entry == Entry::Subject(Subject::Translation) {
                // The books are not graded: the name alone.
            } else if let Entry::Subject(subject) = entry {
                let sections = crate::lessons::subject_sections(&progress, subject, &grid.0, &layout.0, &hanzi);
                let points = crate::lessons::points(&sections);
                commands.spawn((
                    Text::new(format!("{}/{} points earned.", points.earned, points.total)),
                    font(false, 15.0),
                    TextColor(theme.color(&feathers_tokens::TEXT_DIM)),
                    Pickable::IGNORE,
                    ChildOf(text),
                ));
                let shares = std::array::from_fn(|tier| if points.lessons == 0 { 0.0 } else { points.tiers[tier] as f32 / points.lessons as f32 });
                spawn_vials(&mut commands, text, shares, &theme);
            }
            if entry == Entry::Guitar {
                // The stars of the drills of the instrument, a grade per count of stars.
                let catalog = guitar_settings.catalog();
                let record = guitar_progress.get(&guitar_settings.instrument().key()).cloned().unwrap_or_default();
                let (mut total, mut earned, mut tiers) = (0usize, 0u32, [0usize; 3]);
                for exercise in catalog.exercises() {
                    total += 1;
                    let stars = record.exercises.get(&exercise.key).map_or(0, |r| r.stars());
                    earned += stars as u32;
                    if stars > 0 {
                        tiers[stars as usize - 1] += 1;
                    }
                }
                let line = format!("{} drills, {earned}/{} stars earned, {}.", total, total * 3, guitar_settings.instrument.name().to_lowercase());
                commands.spawn((Text::new(line), font(false, 15.0), TextColor(theme.color(&feathers_tokens::TEXT_DIM)), Pickable::IGNORE, ChildOf(text)));
                let shares = std::array::from_fn(|tier| if total == 0 { 0.0 } else { tiers[tier] as f32 / total as f32 });
                spawn_vials(&mut commands, text, shares, &theme);
            }
            if let Entry::Survivor(kind) = entry {
                let best = crate::survivor::best(&progress, kind);
                let line = match best {
                    Some(r) => format!("Best {}, {}.", crate::survivor::clock(r.seconds), r.difficulty.name()),
                    None => format!("Hold out as the {}.", kind.hero()),
                };
                commands.spawn((Text::new(line), font(false, 15.0), TextColor(theme.color(&feathers_tokens::TEXT_DIM)), Pickable::IGNORE, ChildOf(text)));
                let seconds = best.map_or(0.0, |r| r.seconds);
                let shares = crate::survivor::GRADE_SECONDS.map(|s| (seconds / s).min(1.0) as f32);
                spawn_vials(&mut commands, text, shares, &theme);
            }
        }
        }
    }
}

/// The width of the box of the craft or the icon, at the left of a row.
const EMBLEM_WIDTH: f32 = 220.0;

/// The bar of the points: a part per grade, a faint vial each, filled with the share of the
/// lessons that reached the grade (of the way to its time, for Survivor).
fn spawn_vials(commands: &mut Commands, parent: Entity, shares: [f32; 3], theme: &UiTheme) {
    let bar = commands.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }, Pickable::IGNORE, ChildOf(parent))).id();
    for (tier, grade) in [Grade::Good, Grade::Great, Grade::Legendary].into_iter().enumerate() {
        let color = theme.color(&grade.token());
        let share = shares[tier];
        let vial = commands
            .spawn((
                Node { flex_grow: 1.0, flex_basis: px(0), height: px(12), border_radius: BorderRadius::all(px(6)), overflow: Overflow::clip(), ..default() },
                BackgroundColor(color.with_alpha(0.065)),
                Pickable::IGNORE,
                ChildOf(bar),
            ))
            .id();
        commands.spawn((
            Node { width: percent(100.0 * share), height: percent(100), border_radius: BorderRadius::all(px(6)), ..default() },
            BackgroundColor(color),
            Pickable::IGNORE,
            ChildOf(vial),
        ));
    }
}

/// The pixels of the script image, twice its size on the screen.
const SCRIPT_SIZE: (u32, u32) = (600, 240);

/// A word in the Spencerian letters of the course, white on clear: the image node tints it.
fn script_image(word: &str) -> Image {
    use crate::penmanship::letters::{Style, letter};
    let style = Style::Spencerian;
    let figures: Vec<Vec<crate::penmanship::letters::Stroke>> = word.chars().map(|c| letter(c).on_sheet(style)).collect();
    // The width of the word in x-heights, the letters a little apart.
    let bounds = |strokes: &[crate::penmanship::letters::Stroke]| {
        strokes.iter().flat_map(|s| &s.points).fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)))
    };
    // The letters join, as written.
    let gap = 0.0;
    let width: f32 = figures.iter().map(|f| bounds(f).1 - bounds(f).0 + gap).sum::<f32>() - gap;
    let (w, h) = (SCRIPT_SIZE.0 as f32, SCRIPT_SIZE.1 as f32);
    // The height of the word itself, from its lowest point to its highest.
    let (low, high) = figures.iter().flatten().flat_map(|s| &s.points).fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
    let unit = ((w - 24.0) / width).min((h - 24.0) / (high - low));
    let base = (h + (high + low) * unit) / 2.0;
    let mut pixmap = Pixmap::new(SCRIPT_SIZE.0, SCRIPT_SIZE.1).expect("the script image");
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    let stroke = Stroke { width: 0.2 * unit, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    let mut x = (w - width * unit) / 2.0;
    for strokes in &figures {
        let (min_x, max_x) = bounds(strokes);
        for s in strokes {
            let point = |p: Vec2| (x + (p.x - min_x) * unit, base - p.y * unit);
            if s.dot {
                if let Some(p) = s.points.first()
                    && let Some(path) = PathBuilder::from_circle(point(*p).0, point(*p).1, 0.16 * unit)
                {
                    pixmap.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
                }
                continue;
            }
            let mut pb = PathBuilder::new();
            for (i, p) in s.points.iter().enumerate() {
                let (px, py) = point(*p);
                if i == 0 { pb.move_to(px, py) } else { pb.line_to(px, py) }
            }
            if let Some(path) = pb.finish() {
                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }
        x += (max_x - min_x + gap) * unit;
    }
    Image::new(
        Extent3d { width: SCRIPT_SIZE.0, height: SCRIPT_SIZE.1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixmap.data().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_word_has_ink_inside_the_image() {
        let image = script_image(SCRIPT_WORD);
        let data = image.data.expect("pixels");
        let inked = data.chunks(4).filter(|p| p[3] > 0).count();
        assert!(inked > 1000, "{inked}");
        // The corners stay clear.
        assert_eq!(data[3], 0);
    }

    #[test]
    fn a_card_leads_to_its_subject() {
        let mut progress = Progress { mode: ExerciseMode::Hanzi, typing_mode: ExerciseMode::Velocity, words_of: Some(3), ..Progress::default() };
        enter(&mut progress, Subject::Typing);
        assert_eq!((progress.mode, progress.words_of), (ExerciseMode::Velocity, None));
        enter(&mut progress, Subject::Penmanship);
        assert_eq!(progress.mode, ExerciseMode::Penmanship);
        enter(&mut progress, Subject::Translation);
        assert_eq!(progress.mode, ExerciseMode::Book);
        progress.translation_mode = ExerciseMode::Sentences;
        enter(&mut progress, Subject::Translation);
        assert_eq!(progress.mode, ExerciseMode::Sentences);
        // A book left as the touch typing's exercise before the translation had its card.
        progress.typing_mode = ExerciseMode::Book;
        enter(&mut progress, Subject::Typing);
        assert_eq!(progress.mode, ExerciseMode::Basic);
    }
}
