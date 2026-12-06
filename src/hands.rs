//! The hands under the keyboard, each finger in the color of the stripes of its keys. The finger
//! of the next key lifts and glows, the fingers holding a shift, a layer or a modifier key are
//! outlined in the color of the held keys.
//!
//! The guitar drills show the fretting hand the same way ([`spawn_fretting_hand`],
//! [`FrettingTarget`]): the same drawing, colors and lift, the finger of the next note up.
use bevy::feathers::theme::{ThemeBackgroundColor, ThemeBorderColor, UiTheme};
use bevy::prelude::*;

use crate::game::{ActiveLayout, Coach};
use crate::layout::Layout;
use crate::theme::tokens;
use crate::ui::HandsRoot;

const FINGER_WIDTH: f32 = 24.0;
/// From the pinky to the index.
const FINGER_HEIGHTS: [f32; 4] = [34.0, 46.0, 52.0, 46.0];
const LIFT: f32 = 8.0;
/// The lift follows the target at this rate per second.
const LIFT_RATE: f32 = 60.0;
const IDLE_ALPHA: f32 = 0.35;

/// Klavaro's finger number, the thumbs are told apart by their hand.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finger {
    pub finger: u8,
    pub left: bool,
}

impl Finger {
    fn of_key(layout: &Layout, key: usize) -> Finger {
        let spec = &layout.keys[key];
        Finger { finger: spec.finger, left: spec.left }
    }

    fn matches(self, other: Finger) -> bool {
        self.finger == other.finger && (self.finger != 5 || self.left == other.left)
    }
}

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FrettingTarget>()
            .add_systems(Update, ((spawn_hands, update_hands, compact_hands).chain().after(crate::game::GameSystems), update_fretting_hand));
    }
}

/// A finger of the fretting hand of the guitar, by the guitar's number: 1 the index to 4 the
/// pinky. Its color is Klavaro's finger `5 - n` of the left hand, as in the typing.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrettingFinger(pub u8);

/// The finger of the next note of a guitar drill, 1 to 4; `None` for an open string or no note.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FrettingTarget(pub Option<u8>);

/// The fretting hand of the guitar, the left one (the right one for a left-handed player),
/// drawn as the hands of the typing.
pub fn spawn_fretting_hand(commands: &mut Commands, root: Entity, left_handed: bool) {
    spawn_hand_with(commands, root, !left_handed, true);
}

fn spawn_finger_with(commands: &mut Commands, parent: Entity, finger: Finger, width: f32, height: f32, radius: BorderRadius, fretting: bool) {
    let mut entity = commands.spawn((
        Node {
            width: px(width),
            height: px(height),
            border: UiRect::all(px(2)),
            border_radius: radius,
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        UiTransform::default(),
        ChildOf(parent),
    ));
    // A guitar finger is not one of the typing's: the typing's hands do not move it. Its thumb
    // stays still, it holds the neck.
    match (fretting, finger.finger) {
        (false, _) => {
            entity.insert(finger);
        }
        (true, 1..=4) => {
            entity.insert(FrettingFinger(5 - finger.finger));
        }
        (true, 6..=9) => {
            entity.insert(FrettingFinger(finger.finger - 5));
        }
        _ => {}
    }
}

fn spawn_hand(commands: &mut Commands, root: Entity, left: bool) {
    spawn_hand_with(commands, root, left, false);
}

fn spawn_hand_with(commands: &mut Commands, root: Entity, left: bool, fretting: bool) {
    let hand = commands
        .spawn((
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::End, column_gap: px(4), ..default() },
            ChildOf(root),
        ))
        .id();
    let thumb = |commands: &mut Commands| {
        let column = commands
            .spawn((Node { margin: UiRect::bottom(px(6)), ..default() }, ChildOf(hand)))
            .id();
        spawn_finger_with(commands, column, Finger { finger: 5, left }, 40.0, 22.0, BorderRadius::all(px(11)), fretting);
    };
    if !left {
        thumb(commands);
    }
    let palm_column = commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(3), ..default() },
            ChildOf(hand),
        ))
        .id();
    let fingers = commands
        .spawn((
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::End, column_gap: px(5), ..default() },
            ChildOf(palm_column),
        ))
        .id();
    // From the left: the pinky of the left hand, the index of the right hand.
    for i in 0..4 {
        let (finger, height) = if left { (1 + i as u8, FINGER_HEIGHTS[i]) } else { (6 + i as u8, FINGER_HEIGHTS[3 - i]) };
        let radius = BorderRadius::new(px(12), px(12), px(5), px(5));
        spawn_finger_with(commands, fingers, Finger { finger, left }, FINGER_WIDTH, height, radius, fretting);
    }
    commands.spawn((
        Palm,
        Node {
            width: px(4.0 * FINGER_WIDTH + 3.0 * 5.0 + 6.0),
            height: px(28),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::new(px(8), px(8), px(16), px(16)),
            ..default()
        },
        ThemeBackgroundColor(tokens::KEY_BG),
        ThemeBorderColor(tokens::KEY_BORDER),
        ChildOf(palm_column),
    ));
    if left {
        thumb(commands);
    }
}

/// The palm under the fingers, hidden in the compact view.
#[derive(Component)]
struct Palm;

/// Between the hands in the compact view: the layer to hold for the next key, the keyboard
/// is not shown.
#[derive(Component)]
struct LayerChip;

fn spawn_hands(roots: Query<Entity, Added<HandsRoot>>, mut commands: Commands) {
    for root in &roots {
        spawn_hand(&mut commands, root, true);
        commands.spawn((
            Text::new(""),
            TextFont { font_size: FontSize::Px(15.0), ..default() },
            TextColor(Color::NONE),
            Node {
                display: Display::None,
                padding: UiRect::axes(px(10), px(3)),
                margin: UiRect::bottom(px(8)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BorderColor::all(Color::NONE),
            BackgroundColor(Color::NONE),
            LayerChip,
            ChildOf(root),
        ));
        spawn_hand(&mut commands, root, false);
    }
}

/// The compact view: the palms hidden, the chip of the layer shown.
fn compact_hands(
    progress: Res<crate::progress::Progress>,
    coach: Res<Coach>,
    layout: Res<ActiveLayout>,
    theme: Res<UiTheme>,
    mut palms: Query<&mut Node, (With<Palm>, Without<LayerChip>)>,
    mut chips: Query<(&mut Node, &mut Text, &mut TextColor, &mut BorderColor, &mut BackgroundColor), With<LayerChip>>,
) {
    let compact = progress.compact;
    for mut node in &mut palms {
        let display = if compact { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
    }
    let layout = &layout.0;
    let layer = coach.plan(layout, None).map_or(0, |p| p.layer as usize);
    for (mut node, mut text, mut color, mut border, mut background) in &mut chips {
        let display = if compact && layout.layer_names.len() > 1 { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let name = layout.layer_names.get(layer).copied().unwrap_or("Base");
        let label = if layer == 0 { name.to_string() } else { format!("hold {name}") };
        if text.0 != label {
            text.0 = label;
        }
        let tint = theme.color(&tokens::LAYERS[layer.min(tokens::LAYERS.len() - 1)]);
        // The text in the text color, the layer in the frame and the fill.
        let ink = theme.color(&tokens::KEY_TEXT);
        color.0 = if layer == 0 { ink.with_alpha(0.5) } else { ink };
        *border = BorderColor::all(if layer == 0 { Color::NONE } else { tint });
        background.0 = if layer == 0 { Color::NONE } else { tint.with_alpha(0.35) };
    }
}

/// The hands sit under the halves of a split keyboard, closer under a single block.
fn hands_gap(layout: &Layout) -> f32 {
    if layout.split { 150.0 } else { 70.0 }
}

type FingerView<'a> =
    (Entity, &'a Finger, &'a mut BackgroundColor, &'a mut BorderColor, &'a mut UiTransform, Has<BoxShadow>);

#[allow(clippy::too_many_arguments)]
fn update_hands(
    coach: Res<Coach>,
    progress: Res<crate::progress::Progress>,
    keyboard: Res<crate::keyboard::KeyboardView>,
    layout: Res<ActiveLayout>,
    theme: Res<UiTheme>,
    time: Res<Time>,
    mut roots: Query<&mut Node, With<HandsRoot>>,
    mut fingers: Query<FingerView>,
    mut commands: Commands,
) {
    let layout = &layout.0;
    if layout.keys.is_empty() {
        return;
    }
    for mut node in &mut roots {
        let gap = px(hands_gap(layout));
        if node.column_gap != gap {
            node.column_gap = gap;
        }
    }
    let shown = keyboard.shown_layer();
    let plan = coach.plan(layout, shown);
    let target = plan.as_ref().map(|p| Finger::of_key(layout, p.key));
    let holds: Vec<Finger> = plan
        .iter()
        .flat_map(|p| p.shift_key.into_iter().chain(p.layer_key).chain(p.mods.iter().map(|(_, k)| *k)))
        .map(|k| Finger::of_key(layout, k))
        .collect();
    let calm = progress.reduce_motion;
    let step = if calm { f32::INFINITY } else { LIFT_RATE * time.delta_secs() };
    for (entity, finger, background, border, transform, glows) in &mut fingers {
        let color = theme.color(&tokens::FINGERS[finger.finger.min(9) as usize]);
        let is_target = target.is_some_and(|t| t.matches(*finger));
        let is_hold = holds.iter().any(|h| h.matches(*finger));
        let hold = is_hold.then(|| theme.color(&tokens::KEY_HOLD));
        style_finger(FingerLook { color, target: is_target, hold }, (entity, background, border, transform, glows), step, &mut commands);
    }
}

/// How a finger looks: its color, the one to play next, the color of a key it holds.
struct FingerLook {
    color: Color,
    target: bool,
    hold: Option<Color>,
}

/// The fill, the outline, the lift and the glow of a finger, the same for the typing and the
/// guitar: dim at rest, full and lifted with a glow for the next one.
fn style_finger(
    look: FingerLook,
    (entity, mut background, mut border, mut transform, glows): (Entity, Mut<BackgroundColor>, Mut<BorderColor>, Mut<UiTransform>, bool),
    step: f32,
    commands: &mut Commands,
) {
    let FingerLook { color, target, hold } = look;
    let fill = color.with_alpha(if target || hold.is_some() { 1.0 } else { IDLE_ALPHA });
    if background.0 != fill {
        background.0 = fill;
    }
    let outline = hold.unwrap_or(color.with_alpha(0.7));
    if border.top != outline {
        *border = BorderColor::all(outline);
    }
    // The lift, smoothly.
    let lift = if target { -LIFT } else { 0.0 };
    let current = match transform.translation.y {
        Val::Px(y) => y,
        _ => 0.0,
    };
    if current != lift {
        let y = current + (lift - current).clamp(-step, step);
        transform.translation = Val2::px(0.0, y);
    }
    if target && !glows {
        commands.entity(entity).insert(BoxShadow::new(color.with_alpha(0.6), px(0), px(0), px(1), px(10)));
    } else if !target && glows {
        commands.entity(entity).remove::<BoxShadow>();
    }
}

type FrettingView<'a> = (Entity, &'a FrettingFinger, &'a mut BackgroundColor, &'a mut BorderColor, &'a mut UiTransform, Has<BoxShadow>);

/// The fretting hand of a guitar drill: the finger of the next note lifted, in the colors of
/// the typing's left hand.
fn update_fretting_hand(
    target: Res<FrettingTarget>,
    progress: Res<crate::progress::Progress>,
    theme: Res<UiTheme>,
    time: Res<Time>,
    mut fingers: Query<FrettingView>,
    mut commands: Commands,
) {
    let step = if progress.reduce_motion { f32::INFINITY } else { LIFT_RATE * time.delta_secs() };
    for (entity, finger, background, border, transform, glows) in &mut fingers {
        let color = theme.color(&tokens::FINGERS[(5 - finger.0.clamp(1, 4)) as usize]);
        let look = FingerLook { color, target: target.0 == Some(finger.0), hold: None };
        style_finger(look, (entity, background, border, transform, glows), step, &mut commands);
    }
}
