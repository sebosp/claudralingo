//! Moving through the cards of the main menu and the tiles of the lesson list without the
//! mouse: the arrows move a breathing ring from item to item, Enter opens the one it is on.
//! The keys come as [`Nav`] messages, so a gamepad or the remote of a TV box can send them too.
//! Each screen marks its items with [`NavItem`], puts [`Selected`] on the one to start from
//! and observes [`Chosen`], which a click triggers as well (see [`click_chooses`]). A screen
//! that puts no [`Selected`] starts on the item chosen last on it, else on its [`NavStart`],
//! else on its first item out of the top bar ([`NavBar`]): the guitar screens, built again
//! when a setting changes, keep the ring where it was.
use std::collections::HashMap;

use bevy::feathers::theme::UiTheme;
use bevy::input::keyboard::Key;
use bevy::prelude::*;

use crate::theme::tokens;
use crate::ui::Panel;

/// A move or a choice in a menu.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Choose,
}

impl Nav {
    /// The arrows and Enter, an arrow held down repeats, Enter does not.
    pub fn of_key(key: &Key, repeat: bool) -> Option<Nav> {
        match key {
            Key::ArrowUp => Some(Nav::Up),
            Key::ArrowDown => Some(Nav::Down),
            Key::ArrowLeft => Some(Nav::Left),
            Key::ArrowRight => Some(Nav::Right),
            Key::Enter if !repeat => Some(Nav::Choose),
            _ => None,
        }
    }
}

/// An item of the menu of a panel.
#[derive(Component, Debug, Clone, Copy)]
pub struct NavItem(pub Panel);

/// The item the ring is on, one per panel.
#[derive(Component, Debug)]
pub struct Selected;

/// Scroll the item into view: on the item to start from and after an arrow, not after a click.
#[derive(Component, Debug)]
pub struct Reveal;

/// The item to start from on a screen that has none [`Selected`] and was not visited yet.
#[derive(Component, Debug)]
pub struct NavStart;

/// An item of the top bar (back, help...): not the one to start from.
#[derive(Component, Debug)]
pub struct NavBar;

/// The item selected last on each screen, by its place in the reading order.
#[derive(Resource, Default)]
struct Memory(HashMap<(Panel, u32), usize>);

/// The screen shown: the panel, and in the guitar its screen.
fn page(panel: Panel, guitar: Option<&State<crate::guitar::ui::Screen>>) -> (Panel, u32) {
    let screen = if panel == Panel::Guitar { guitar.map_or(0, |s| *s.get() as u32) } else { 0 };
    (panel, screen)
}

/// A click on an item chooses it, as Enter, and the ring goes to it. Observe it on the item.
pub fn click_chooses(click: On<bevy::picking::events::PointerClick>, selected: Query<(Entity, &NavItem), With<Selected>>, items: Query<&NavItem>, mut commands: Commands) {
    let entity = click.event_target();
    let Ok(item) = items.get(entity) else {
        return;
    };
    for (old, other) in &selected {
        if other.0 == item.0 && old != entity {
            commands.entity(old).remove::<(Selected, Reveal)>().insert(ring(None));
        }
    }
    commands.entity(entity).insert(Selected);
    commands.trigger(Chosen { entity });
}

/// Enter on an item, or a click.
#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct Chosen {
    pub entity: Entity,
}

/// The ring around the selected item, outside its border.
const RING_WIDTH: f32 = 3.0;
const RING_OFFSET: f32 = 3.0;
/// One breath, in and out.
const BREATH_SECONDS: f32 = 1.8;
/// The space kept above and below an item scrolled into view.
const REVEAL_MARGIN: f32 = 16.0;

pub struct NavPlugin;

impl Plugin for NavPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Nav>()
            .init_resource::<Memory>()
            .add_systems(Update, (navigate, choose_default, breathe, reveal, remember).chain().after(crate::game::GameSystems));
    }
}

/// The ring on an item, `None` to take it off.
pub fn ring(color: Option<Color>) -> Outline {
    Outline::new(px(RING_WIDTH), px(RING_OFFSET), color.unwrap_or(Color::NONE))
}

/// The start of a menu: the ring on this item, scrolled into view.
pub fn start_on(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).insert((Selected, Reveal, ring(None)));
}

/// The bounds of a node in logical pixels, y down.
fn bounds(node: &ComputedNode, transform: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor;
    Rect::from_center_size(transform.translation * scale, node.size() * scale)
}

/// The items in the reading order: by rows from the top, from the left in a row.
fn reading_order(items: &[Rect]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| {
        let (a, b) = (items[*a], items[*b]);
        a.min.y.round().total_cmp(&b.min.y.round()).then(a.min.x.total_cmp(&b.min.x))
    });
    order
}

/// The next item from `from` in a direction. Left and right go in the reading order, from the
/// end of a row to the start of the next; up and down to the nearest row above or below, its
/// item nearest in x.
pub fn next(from: usize, items: &[Rect], nav: Nav) -> Option<usize> {
    let here = items[from];
    match nav {
        Nav::Left | Nav::Right => {
            let order = reading_order(items);
            let at = order.iter().position(|i| *i == from)?;
            let to = if nav == Nav::Right { at.checked_add(1) } else { at.checked_sub(1) }?;
            order.get(to).copied()
        }
        Nav::Up | Nav::Down => {
            let down = nav == Nav::Down;
            let beyond = |r: &Rect| if down { r.min.y >= here.max.y - 1.0 } else { r.max.y <= here.min.y + 1.0 };
            let row_y = items
                .iter()
                .filter(|r| beyond(r))
                .map(|r| r.center().y)
                .reduce(|a, b| if down { a.min(b) } else { a.max(b) })?;
            (0..items.len())
                .filter(|i| beyond(&items[*i]) && (items[*i].center().y - row_y).abs() < 2.0)
                .min_by(|a, b| (items[*a].center().x - here.center().x).abs().total_cmp(&(items[*b].center().x - here.center().x).abs()))
        }
        Nav::Choose => None,
    }
}

/// The arrows move the ring among the items of the open panel, Enter chooses.
fn navigate(
    mut navs: MessageReader<Nav>,
    panel: Res<Panel>,
    items: Query<(Entity, &NavItem, &ComputedNode, &UiGlobalTransform, Has<Selected>)>,
    mut commands: Commands,
) {
    for nav in navs.read() {
        let shown: Vec<(Entity, Rect, bool)> = items
            .iter()
            .filter(|(_, item, node, _, _)| item.0 == *panel && node.size().x > 0.0)
            .map(|(e, _, node, transform, selected)| (e, bounds(node, transform), selected))
            .collect();
        if shown.is_empty() {
            continue;
        }
        let Some(from) = shown.iter().position(|(_, _, selected)| *selected) else {
            // Nothing selected yet: the first item.
            start_on(&mut commands, shown[0].0);
            continue;
        };
        if *nav == Nav::Choose {
            commands.trigger(Chosen { entity: shown[from].0 });
            continue;
        }
        let rects: Vec<Rect> = shown.iter().map(|(_, r, _)| *r).collect();
        if let Some(to) = next(from, &rects, *nav) {
            commands.entity(shown[from].0).remove::<(Selected, Reveal)>().insert(ring(None));
            start_on(&mut commands, shown[to].0);
        }
    }
}

/// An item for [`choose_default`]: its place, selected, a start, in the top bar.
type DefaultItem<'a> = (Entity, &'a NavItem, &'a ComputedNode, &'a UiGlobalTransform, Has<Selected>, Has<NavStart>, Has<NavBar>);

/// A screen shown without a selected item: the ring on the one chosen last there, else on its
/// start, else on its first item out of the top bar.
fn choose_default(
    panel: Res<Panel>,
    guitar: Option<Res<State<crate::guitar::ui::Screen>>>,
    memory: Res<Memory>,
    items: Query<DefaultItem>,
    mut commands: Commands,
) {
    let mine = || items.iter().filter(|(_, item, ..)| item.0 == *panel);
    if mine().any(|(.., selected, _, _)| selected) {
        return;
    }
    let shown: Vec<_> = mine().filter(|(_, _, node, ..)| node.size().x > 0.0).collect();
    if shown.is_empty() {
        return;
    }
    let rects: Vec<Rect> = shown.iter().map(|(_, _, node, transform, ..)| bounds(node, transform)).collect();
    let order = reading_order(&rects);
    let pick = memory
        .0
        .get(&page(*panel, guitar.as_deref()))
        .map(|i| order[(*i).min(order.len() - 1)])
        .or_else(|| shown.iter().position(|(.., start, _)| *start))
        .or_else(|| order.iter().copied().find(|i| !shown[*i].6))
        .unwrap_or(order[0]);
    start_on(&mut commands, shown[pick].0);
}

/// Keeps the place of the selected item of the screen, for [`choose_default`].
fn remember(
    panel: Res<Panel>,
    guitar: Option<Res<State<crate::guitar::ui::Screen>>>,
    mut memory: ResMut<Memory>,
    items: Query<(&NavItem, &ComputedNode, &UiGlobalTransform, Has<Selected>)>,
) {
    let shown: Vec<_> = items.iter().filter(|(item, node, ..)| item.0 == *panel && node.size().x > 0.0).collect();
    let Some(selected) = shown.iter().position(|(.., selected)| *selected) else {
        return;
    };
    let rects: Vec<Rect> = shown.iter().map(|(_, node, transform, _)| bounds(node, transform)).collect();
    if let Some(at) = reading_order(&rects).iter().position(|i| *i == selected) {
        let key = page(*panel, guitar.as_deref());
        if memory.0.get(&key) != Some(&at) {
            memory.0.insert(key, at);
        }
    }
}

/// The ring breathes, brighter and fainter; steady with reduced motion.
fn breathe(
    time: Res<Time<Real>>,
    progress: Res<crate::progress::Progress>,
    theme: Res<UiTheme>,
    mut rings: Query<&mut Outline, With<Selected>>,
) {
    let breath = 0.5 - 0.5 * (std::f32::consts::TAU * time.elapsed_secs() / BREATH_SECONDS).cos();
    let alpha = if progress.reduce_motion { 1.0 } else { 0.3 + 0.7 * breath };
    let color = theme.color(&tokens::CURSOR).with_alpha(alpha);
    for mut outline in &mut rings {
        outline.color = color;
    }
}

/// Scrolls the nearest scrolling ancestor so that the item to reveal is in view, once its layout
/// is known.
fn reveal(
    items: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<Reveal>>,
    parents: Query<&ChildOf>,
    mut areas: Query<(&Node, &ComputedNode, &UiGlobalTransform, &mut ScrollPosition)>,
    mut commands: Commands,
) {
    for (entity, node, transform) in &items {
        if node.size().y <= 0.0 {
            continue;
        }
        commands.entity(entity).remove::<Reveal>();
        let item = bounds(node, transform);
        for ancestor in parents.iter_ancestors(entity) {
            let Ok((area_node, computed, area_transform, mut position)) = areas.get_mut(ancestor) else {
                continue;
            };
            if area_node.overflow.y != OverflowAxis::Scroll {
                continue;
            }
            let area = bounds(computed, area_transform);
            let scale = computed.inverse_scale_factor;
            let room = (computed.content_size().y * scale - area.height()).max(0.0);
            let delta = scroll_delta(item, area, REVEAL_MARGIN);
            let y = (position.y + delta).clamp(0.0, room);
            if position.y != y {
                position.y = y;
            }
            break;
        }
    }
}

/// How far to scroll down (up when negative) for the item to be in the area, with a margin.
fn scroll_delta(item: Rect, area: Rect, margin: f32) -> f32 {
    if item.min.y < area.min.y + margin {
        item.min.y - area.min.y - margin
    } else if item.max.y > area.max.y - margin {
        (item.max.y - area.max.y + margin).min(item.min.y - area.min.y - margin)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(x: f32, y: f32, w: f32) -> Rect {
        Rect::new(x, y, x + w, y + 64.0)
    }

    #[test]
    fn the_arrows_follow_the_rows() {
        // Two rows of three tiles, then a section with a wide tile under the middle.
        let items = [
            tile(0.0, 0.0, 96.0),
            tile(100.0, 0.0, 96.0),
            tile(200.0, 0.0, 96.0),
            tile(0.0, 70.0, 96.0),
            tile(100.0, 70.0, 96.0),
            tile(200.0, 70.0, 96.0),
            tile(80.0, 200.0, 168.0),
        ];
        assert_eq!(next(0, &items, Nav::Right), Some(1));
        // The end of a row goes on to the next one, and back.
        assert_eq!(next(2, &items, Nav::Right), Some(3));
        assert_eq!(next(3, &items, Nav::Left), Some(2));
        assert_eq!(next(0, &items, Nav::Left), None);
        assert_eq!(next(6, &items, Nav::Right), None);
        // Up and down keep the column.
        assert_eq!(next(1, &items, Nav::Down), Some(4));
        assert_eq!(next(5, &items, Nav::Up), Some(2));
        assert_eq!(next(5, &items, Nav::Down), Some(6));
        assert_eq!(next(6, &items, Nav::Up), Some(4));
        assert_eq!(next(1, &items, Nav::Up), None);
    }

    #[test]
    fn an_item_out_of_view_scrolls_in() {
        let area = Rect::new(0.0, 100.0, 800.0, 500.0);
        assert_eq!(scroll_delta(tile(0.0, 200.0, 96.0), area, 16.0), 0.0);
        // Below: just enough for its bottom and the margin.
        assert_eq!(scroll_delta(tile(0.0, 480.0, 96.0), area, 16.0), 60.0);
        // Above: its top and the margin.
        assert_eq!(scroll_delta(tile(0.0, 60.0, 96.0), area, 16.0), -56.0);
    }
}
