//! The look shared by the screens: colors, fonts, buttons, the top bar with the microphone, the
//! scrolling, and the screen state.
use bevy::color::Mix;
use bevy::feathers::theme::UiTheme;
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::events::{PointerDrag, PointerScroll};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};


#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    /// The guitar mode closed: the rest of claudralingo shows, see [`crate::ui::Panel::Guitar`].
    #[default]
    Away,
    Menu,
    /// The list of the drill levels.
    Drills,
    /// The scale exercises.
    Scales,
    /// The Guitar Pro songs.
    Songs,
    /// A drill being played.
    Drill,
    Learn,
    Find,
    /// The shapes of the fretboard, the first level of "Find them all".
    FindTutorial,
    Stats,
    Help,
}

impl Screen {
    /// The screens that listen to the microphone; the menus and the lists do not.
    pub fn listens(self) -> bool {
        matches!(self, Screen::Drill | Screen::Learn)
    }

    /// Where Escape and the back button go: a drill back to the page it was opened from.
    pub fn back(self, drill_from: &ReturnTo) -> Screen {
        match self {
            Screen::Drill => drill_from.0,
            Screen::FindTutorial => Screen::Find,
            // The menu of the guitar goes back to the main menu of claudralingo.
            Screen::Menu | Screen::Away => Screen::Away,
            _ => Screen::Menu,
        }
    }
}

/// The page a drill was opened from: the drills or the scales.
#[derive(Resource, Debug, Clone, Copy)]
pub struct ReturnTo(pub Screen);

impl Default for ReturnTo {
    fn default() -> Self {
        ReturnTo(Screen::Menu)
    }
}

pub mod colors {
    use bevy::prelude::{Alpha, Color};

    use crate::guitar::theme::current;

    /// The colors of the theme in use, see [`crate::guitar::theme`].
    pub fn bg() -> Color {
        current().bg
    }
    pub fn panel() -> Color {
        current().panel
    }
    pub fn button() -> Color {
        current().button
    }
    pub fn button_hover() -> Color {
        current().button_hover
    }
    pub fn selected() -> Color {
        current().selected
    }
    pub fn text() -> Color {
        current().text
    }
    pub fn dim() -> Color {
        current().dim
    }
    pub fn accent() -> Color {
        current().accent
    }
    pub fn ok() -> Color {
        current().ok
    }
    pub fn bad() -> Color {
        current().bad
    }
    pub fn reveal() -> Color {
        current().reveal
    }
    pub fn locked() -> Color {
        current().locked
    }
    /// The staff: the panel with lines of the text color.
    pub fn paper() -> Color {
        panel()
    }
    pub fn ink() -> Color {
        text()
    }

    /// The fretboard, the same in every theme.
    pub const WOOD: Color = Color::srgb(0.24, 0.16, 0.11);
    pub const FRET: Color = Color::srgb(0.72, 0.72, 0.70);
    pub const NUT: Color = Color::srgb(0.90, 0.87, 0.78);
    pub const STRING: Color = Color::srgb(0.85, 0.81, 0.72);
    pub const INLAY: Color = Color::srgb(0.88, 0.85, 0.78);

    /// Open, index, middle, ring and pinky: the colors of the same fingers in the touch typing,
    /// see [`crate::guitar::theme::Palette::fingers`].
    pub fn finger(finger: usize) -> Color {
        current().fingers[finger.min(4)]
    }

    /// A note already played on the fretboard and in the tablature: neutral, not a finger color.
    pub fn played() -> Color {
        dim().with_alpha(0.7)
    }

    /// A note played right and in time, as a character typed right (`CHAR_CORRECT`).
    pub fn correct() -> Color {
        current().correct
    }
    /// A note played right after a wrong one, or off the beat, as a character retyped
    /// (`CHAR_RETOUCHED`).
    pub fn retouched() -> Color {
        current().retouched
    }
}

#[derive(Resource, Clone)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
    /// Noto Music: the clefs, the sharps and the flats.
    pub music: Handle<Font>,
    /// Barlow Condensed SemiBold: the titles, the labels and the numbers, drawn for road signs
    /// read from afar as the screen is from the instrument.
    pub display: Handle<Font>,
    /// The monospaced font of claudralingo: the numbers that change as one plays (the accuracy,
    /// the frequency), each digit as wide as the others, so nothing moves.
    pub mono: Handle<Font>,
}

impl Fonts {
    pub fn mono(&self, size: f32) -> TextFont {
        TextFont { font: FontSource::Handle(self.mono.clone()), font_size: FontSize::Px(size), ..default() }
    }

    pub fn text(&self, size: f32) -> TextFont {
        TextFont { font: FontSource::Handle(self.regular.clone()), font_size: FontSize::Px(size), ..default() }
    }

    pub fn bold(&self, size: f32) -> TextFont {
        TextFont { font: FontSource::Handle(self.bold.clone()), font_size: FontSize::Px(size), ..default() }
    }

    pub fn display(&self, size: f32) -> TextFont {
        TextFont { font: FontSource::Handle(self.display.clone()), font_size: FontSize::Px(size), ..default() }
    }

    pub fn music(&self, size: f32) -> TextFont {
        TextFont { font: FontSource::Handle(self.music.clone()), font_size: FontSize::Px(size), ..default() }
    }
}

/// The type scale, about 1.25 apart: the captions, the text, the lead text, the headings, the
/// titles, the numbers, the note to play.
pub mod size {
    pub const CAPTION: f32 = 13.0;
    pub const TEXT: f32 = 15.0;
    pub const LEAD: f32 = 17.0;
    pub const HEADING: f32 = 21.0;
    pub const TITLE: f32 = 27.0;
    pub const NUMBER: f32 = 34.0;
    pub const HERO: f32 = 44.0;
}

/// The icons drawn by the game: a star, white, tinted by [`ImageNode::color`].
#[derive(Resource, Clone)]
pub struct Icons {
    pub star: Handle<Image>,
    pub gear: Handle<Image>,
    /// A metronome: the case and its pendulum.
    pub metronome: Handle<Image>,
}

impl FromWorld for Icons {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        Icons { star: images.add(star_image(64)), gear: images.add(gear_image(64)), metronome: images.add(metronome_image(64)) }
    }
}

/// A shape in white with soft edges (4x4 samples per pixel), from a test of the points of the
/// unit square.
fn shape_image(size: u32, inside: impl Fn(Vec2) -> bool) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let hits = (0..16)
                .filter(|s| {
                    let p = Vec2::new(x as f32 + (s % 4) as f32 / 4.0 + 0.125, y as f32 + (s / 4) as f32 / 4.0 + 0.125) / size as f32;
                    inside(p)
                })
                .count();
            data.extend_from_slice(&[255, 255, 255, (hits * 255 / 16) as u8]);
        }
    }
    Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// A five-pointed star.
fn star_image(size: u32) -> Image {
    // The ten corners, the outer ones on a circle, the inner ones on a smaller one.
    let corners: Vec<Vec2> = (0..10)
        .map(|i| {
            let angle = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
            let radius = if i % 2 == 0 { 0.5 } else { 0.2 };
            Vec2::new(0.5 + radius * angle.cos(), 0.53 + radius * angle.sin())
        })
        .collect();
    shape_image(size, |p| {
        let mut inside = false;
        for (i, a) in corners.iter().enumerate() {
            let b = corners[(i + 1) % corners.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    })
}

/// A gear: a ring with eight teeth around a hole.
fn gear_image(size: u32) -> Image {
    shape_image(size, |p| {
        let d = p - Vec2::splat(0.5);
        let r = d.length();
        let teeth = 8.0;
        let phase = (d.y.atan2(d.x) / std::f32::consts::TAU * teeth).rem_euclid(1.0);
        let outer = if (0.25..0.75).contains(&phase) { 0.48 } else { 0.36 };
        r <= outer && r >= 0.15
    })
}

/// A metronome: the outline of its case, a pyramid on a base, and the pendulum leaning right
/// with its weight.
fn metronome_image(size: u32) -> Image {
    fn near_segment(p: Vec2, a: Vec2, b: Vec2, width: f32) -> bool {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        (a + ab * t).distance(p) <= width / 2.0
    }
    shape_image(size, |p| {
        let (top, bottom) = (0.08, 0.86);
        let half = |y: f32, inset: f32| 0.13 + (y - top) / (bottom - top) * 0.25 - inset;
        let in_case = |inset: f32| p.y >= top + inset && p.y <= bottom - inset * 0.5 && (p.x - 0.5).abs() <= half(p.y, inset);
        let outline = in_case(0.0) && !in_case(0.085);
        let base = (0.84..=0.95).contains(&p.y) && (p.x - 0.5).abs() <= 0.42;
        let pivot = Vec2::new(0.5, 0.74);
        let tip = Vec2::new(0.74, 0.14);
        let pendulum = near_segment(p, pivot, tip, 0.075);
        let weight = p.distance(pivot.lerp(tip, 0.6)) <= 0.08;
        outline || base || pendulum || weight
    })
}

/// The color of `earned` stars: Good, Great, Legendary, the grades of claudralingo.
pub fn star_color(earned: u8) -> Color {
    let grades = crate::guitar::theme::current().grades;
    grades[(earned.clamp(1, 3) - 1) as usize]
}

/// Three stars, `earned` of them lit in the color of their grade.
pub fn spawn_stars(parent: &mut ChildSpawnerCommands, earned: u8, size: f32, icons: &Icons) {
    parent.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(1), ..default() }, Pickable::IGNORE)).with_children(|row| {
        for n in 0..3 {
            let color = if n < earned { star_color(earned) } else { colors::dim().with_alpha(0.35) };
            row.spawn((
                Node { width: px(size), height: px(size), ..default() },
                ImageNode::new(icons.star.clone()).with_color(color),
                Pickable::IGNORE,
            ));
        }
    });
}


/// A button: its colors at rest and under the pointer.
#[derive(Component, Clone, Copy)]
pub struct Btn {
    pub color: Color,
    pub hover: Color,
}

/// A node scrolled by the wheel and by dragging.
#[derive(Component)]
pub struct Scrollable;

/// The scroll of the screen shown. A screen built again in place (a setting changed on it, a
/// level opened at random, another theme, the next level) comes back where it was; another
/// screen starts at the top.
#[derive(Resource, Default)]
struct ScrollMemory {
    y: f32,
    /// The scroll to put back, for a few frames: the first layout of the new screen may not
    /// have all its height yet and would clamp it.
    restore: Option<(f32, u8)>,
}

/// The frames a scroll is put back for.
const RESTORE_FRAMES: u8 = 6;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .init_resource::<ReturnTo>()
            .init_resource::<ScrollMemory>()
            .add_message::<RestartDrill>()
            .add_message::<StepDrill>()
            .add_systems(Update, (screen_changed, restore_scroll, remember_scroll).chain())
            .add_systems(Update, (navigable_buttons, hover_buttons, escape_goes_back, apply_theme));
    }

    /// The fonts are there before the first screen is entered, which happens before `Startup`.
    fn finish(&self, app: &mut App) {
        app.init_resource::<Fonts>().init_resource::<Icons>();
    }
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let mono = world.resource::<AssetServer>().load(bevy::feathers::constants::fonts::MONO);
        let mut fonts = world.resource_mut::<Assets<Font>>();
        let mut load = |bytes: &[u8]| fonts.add(Font::from_bytes(bytes.to_vec()));
        Fonts {
            regular: load(include_bytes!("../../assets/guitar/fonts/FiraSans-Regular.ttf")),
            bold: load(include_bytes!("../../assets/guitar/fonts/FiraSans-Bold.ttf")),
            music: load(include_bytes!("../../assets/guitar/fonts/NotoMusic-Regular.ttf")),
            display: load(include_bytes!("../../assets/guitar/fonts/BarlowCondensed-SemiBold.ttf")),
            mono,
        }
    }
}

/// The theme of claudralingo changed: the guitar takes its colors, and the screen is spawned
/// again in them. The camera and its clear color are claudralingo's.
fn apply_theme(theme: Res<UiTheme>, screen: Res<State<Screen>>, mut next: ResMut<NextState<Screen>>) {
    if !theme.is_changed() {
        return;
    }
    crate::guitar::theme::set(crate::guitar::theme::of_theme(&theme));
    if *screen.get() != Screen::Away {
        next.set(*screen.get());
    }
}

/// Every button of the guitar is an item of the arrows and Enter, see [`crate::nav`]; a click
/// chooses it as Enter does.
fn navigable_buttons(buttons: Query<Entity, Added<Btn>>, mut commands: Commands) {
    for entity in &buttons {
        commands
            .entity(entity)
            .insert((crate::nav::NavItem(crate::ui::Panel::Guitar), crate::nav::ring(None)))
            .observe(crate::nav::click_chooses);
    }
}

fn hover_buttons(mut buttons: Query<(&Hovered, &Btn, &mut BackgroundColor), Changed<Hovered>>) {
    for (hovered, btn, mut bg) in &mut buttons {
        bg.0 = if hovered.get() { btn.hover } else { btn.color };
    }
}

/// Esc goes back a screen; out of a drill it takes two, as out of a typing lesson
/// ([`crate::home::SecondEscape`]).
fn escape_goes_back(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    from: Res<ReturnTo>,
    time: Res<Time<Real>>,
    mut second: ResMut<crate::home::SecondEscape>,
    mut next: ResMut<NextState<Screen>>,
) {
    if !keys.just_pressed(KeyCode::Escape) || *screen.get() == Screen::Away {
        return;
    }
    if *screen.get() == Screen::Drill && !second.pressed(time.elapsed_secs_f64(), "leave the lesson") {
        return;
    }
    next.set(screen.get().back(&from));
}

/// A text bundle.
pub fn label(text: impl Into<String>, font: TextFont, color: Color) -> impl Bundle {
    (Text::new(text), font, TextColor(color), Pickable::IGNORE)
}

/// A button without content, its `Node` can be replaced.
pub fn button_frame(color: Color) -> impl Bundle {
    let hover = color.mix(&Color::WHITE, 0.12);
    (
        Node {
            padding: UiRect::axes(px(16), px(9)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(color),
        Btn { color, hover },
        Hovered::default(),
    )
}

/// A button with a text; the click is an observer of the caller.
pub fn button(text: impl Into<String>, fonts: &Fonts, color: Color) -> impl Bundle {
    (button_frame(color), children![label(text, fonts.text(18.0), colors::text())])
}

/// A smaller square button, for the + and - of the settings.
pub fn small_button(text: impl Into<String>, fonts: &Fonts) -> impl Bundle {
    (
        Node {
            width: px(38),
            height: px(34),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(colors::button()),
        Btn { color: colors::button(), hover: colors::button_hover() },
        Hovered::default(),
        children![label(text, fonts.bold(20.0), colors::text())],
    )
}

/// The root of a screen: the whole window, a column, despawned when the screen is left. In
/// viewport units: the percentages of a root node grow with the content, and the scroll areas
/// under it would never scroll.
pub fn screen_root(screen: Screen) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, width: vw(100), height: vh(100), flex_direction: FlexDirection::Column, ..default() },
        // Over the panels of claudralingo, opaque: the trainer under it stays put.
        GlobalZIndex(60),
        BackgroundColor(colors::bg()),
        DespawnOnExit(screen),
    )
}

/// The bar on top of every guitar screen, the toolbar of the typing: its pane color, its icons
/// (the main menu at the left, the lessons, the statistics and the help at the right) and the
/// name of the screen in the middle, dim. A drill hides it while a round is played, keeping its
/// place, as the typing does; see [`TopBar`].
pub fn spawn_top_bar(parent: &mut ChildSpawnerCommands, title: &str, screen: Screen, fonts: &Fonts) {
    spawn_bar(parent, title, None, screen, fonts);
}

/// The top bar of a drill: the lesson between ‹ and › as in the typing ("Sequence 03/48" and
/// its finger order), the circling arrow, and the gear of the metronome section by the stats.
pub fn spawn_drill_bar(parent: &mut ChildSpawnerCommands, title: &str, keys: &str, fonts: &Fonts) {
    spawn_bar(parent, title, Some(keys), Screen::Drill, fonts);
}

fn spawn_bar(parent: &mut ChildSpawnerCommands, title: &str, keys: Option<&str>, screen: Screen, fonts: &Fonts) {
    use crate::icons::Icon;
    parent
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::all(px(8)),
                flex_shrink: 0.0,
                ..default()
            },
            bevy::feathers::theme::ThemeBackgroundColor(bevy::feathers::tokens::PANE_HEADER_BG),
            TopBar,
        ))
        .with_children(|bar| {
            bar.spawn(icon_button(Icon::Home)).observe(|_: On<crate::nav::Chosen>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Away));
            bar.spawn(Node { flex_grow: 1.0, ..default() });
            if keys.is_some() {
                bar.spawn((icon_frame(), children![label("‹", fonts.bold(18.0), colors::text())]))
                    .observe(|_: On<crate::nav::Chosen>, mut step: MessageWriter<StepDrill>| {
                        step.write(StepDrill { forward: false });
                    });
            }
            bar.spawn(label(title, fonts.text(15.0), colors::dim()));
            if let Some(keys) = keys.filter(|k| !k.is_empty()) {
                bar.spawn(label(keys, fonts.bold(15.0), colors::text()));
            }
            if keys.is_some() {
                bar.spawn((icon_frame(), children![label("›", fonts.bold(18.0), colors::text())]))
                    .observe(|_: On<crate::nav::Chosen>, mut step: MessageWriter<StepDrill>| {
                        step.write(StepDrill { forward: true });
                    });
            }
            if screen == Screen::Drill {
                bar.spawn(icon_button(Icon::Restart)).observe(|_: On<crate::nav::Chosen>, mut restart: MessageWriter<RestartDrill>| {
                    restart.write(RestartDrill);
                });
            }
            bar.spawn(Node { flex_grow: 1.0, ..default() });
            if screen != Screen::Menu {
                bar.spawn(icon_button(Icon::Lessons)).observe(move |_: On<crate::nav::Chosen>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Menu));
            }
            if screen != Screen::Stats {
                bar.spawn(icon_button(Icon::Stats)).observe(|_: On<crate::nav::Chosen>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Stats));
            }
            // The speaker of a drill: each note sounds at its time, on or off (lit when on).
            if screen == Screen::Drill {
                bar.spawn((icon_button(Icon::Listen), PlayNotesButton)).observe(
                    |_: On<crate::nav::Chosen>, mut settings: ResMut<crate::guitar::settings::Settings>| {
                        settings.reference_notes = !settings.reference_notes;
                        settings.save();
                    },
                );
            }
            // The metronome of a drill opens its section: the clicks, the tempo and the target.
            if screen == Screen::Drill {
                bar.spawn(icon_button(Icon::Metronome)).observe(|_: On<crate::nav::Chosen>, mut settings: ResMut<crate::guitar::settings::Settings>| {
                    settings.metronome_panel = !settings.metronome_panel;
                    settings.save();
                });
            }
            if screen != Screen::Help {
                bar.spawn((
                    icon_frame(),
                    children![label("?", fonts.bold(17.0), colors::text())],
                ))
                .observe(|_: On<crate::nav::Chosen>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Help));
            }
        });
}

/// The top bar of a guitar screen, hidden in the middle of a round of a drill.
#[derive(Component)]
pub struct TopBar;

/// The speaker of the top bar of a drill, lit while the notes sound on the speaker.
#[derive(Component)]
pub struct PlayNotesButton;

/// The circling arrow of the top bar, or F5: the round of the drill again.
#[derive(Message, Debug, Clone, Copy)]
pub struct RestartDrill;

/// The ‹ › of the top bar of a drill: the lesson before or after on its page.
#[derive(Message, Debug, Clone, Copy)]
pub struct StepDrill {
    pub forward: bool,
}

/// A square button of the top bar, as the buttons of the typing's toolbar.
fn icon_frame() -> impl Bundle {
    (
        Node {
            width: px(36),
            height: px(32),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(colors::button()),
        Btn { color: colors::button(), hover: colors::button_hover() },
        Hovered::default(),
        crate::nav::NavBar,
    )
}

/// A button with one of claudralingo's icons ([`crate::icons`]), the typing's.
fn icon_button(icon: crate::icons::Icon) -> impl Bundle {
    (
        icon_frame(),
        children![(
            Node { width: px(crate::icons::SHOWN), height: px(crate::icons::SHOWN), ..default() },
            ImageNode::default(),
            crate::icons::IconNode(icon),
            Pickable::IGNORE,
        )],
    )
}

fn screen_changed(mut transitions: MessageReader<StateTransitionEvent<Screen>>, mut memory: ResMut<ScrollMemory>) {
    for transition in transitions.read() {
        if transition.exited == transition.entered {
            memory.restore = Some((memory.y, RESTORE_FRAMES));
        } else {
            *memory = ScrollMemory::default();
        }
    }
}

fn restore_scroll(mut memory: ResMut<ScrollMemory>, mut areas: Query<&mut ScrollPosition, With<Scrollable>>) {
    let Some((y, frames)) = memory.restore else {
        return;
    };
    for mut position in &mut areas {
        if position.y != y {
            position.y = y;
        }
    }
    memory.restore = frames.checked_sub(1).filter(|f| *f > 0).map(|f| (y, f));
}

fn remember_scroll(mut memory: ResMut<ScrollMemory>, areas: Query<&ScrollPosition, (With<Scrollable>, Changed<ScrollPosition>)>) {
    if memory.restore.is_some() {
        return;
    }
    for position in &areas {
        memory.y = position.y;
    }
}

/// The wheel scrolls the [`Scrollable`] under the pointer, a drag (a finger) too; not with Ctrl.
pub fn scroll_on_wheel(
    mut scroll: On<PointerScroll>,
    ratio: Res<MouseScrollPixelsPerLine>,
    keys: Res<ButtonInput<KeyCode>>,
    mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<Scrollable>>,
) {
    scroll.propagate(false);
    // With Ctrl (Cmd on macOS) the wheel zooms, see `crate::zoom`.
    if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
        || (cfg!(target_os = "macos") && keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]))
    {
        return;
    }
    let delta = scroll.to_pixels(&ratio);
    if let Ok((node, mut position)) = areas.get_mut(scroll.entity) {
        scroll_by(node, &mut position, -delta.y);
    }
}

pub fn scroll_on_drag(mut drag: On<PointerDrag>, mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<Scrollable>>) {
    drag.propagate(false);
    let dy = -drag.delta.y;
    if let Ok((node, mut position)) = areas.get_mut(drag.entity) {
        scroll_by(node, &mut position, dy);
    }
}

fn scroll_by(node: &ComputedNode, position: &mut ScrollPosition, dy: f32) {
    let visible = node.size().y * node.inverse_scale_factor;
    let content = node.content_size().y * node.inverse_scale_factor;
    let y = (position.y + dy).clamp(0.0, (content - visible).max(0.0));
    if position.y != y {
        position.y = y;
    }
}

/// A scrolling column filling the rest of the screen.
pub fn scroll_area() -> impl Bundle {
    (
        Node {
            width: percent(100),
            flex_grow: 1.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            padding: UiRect::all(px(16)),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollPosition::default(),
        Scrollable,
    )
}

/// Formats a ratio as a percentage.
pub fn percent_text(ratio: f32) -> String {
    format!("{:.0}%", ratio * 100.0)
}
