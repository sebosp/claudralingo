//! The settings of the guitar: the instrument and its strings, the microphone with a tuner to
//! check it, the games. They are the Guitar tab of claudralingo's settings, in its controls and
//! sizes ([`view`]); every change is saved at once.
use bevy::feathers::controls::*;
use bevy::feathers::display::{caption, label, label_dim};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::ui::{Checked, Selected};
use bevy::ui_widgets::{Activate, ValueChange};

use crate::guitar::music::{InstrumentKind, RETUNE_RANGE, TuningPreset, midi_name};
use crate::guitar::settings::Settings;

pub struct SettingsScreenPlugin;

impl Plugin for SettingsScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (sync, sync_scale));
    }
}

/// A setting with a value shown between − and +.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Value {
    #[default]
    Strings,
    Frets,
    Gate,
    HintDelay,
    DrillLength,
}

impl Value {
    fn shown(self, s: &Settings) -> String {
        match self {
            Value::Strings => s.strings.to_string(),
            Value::Frets => s.frets.to_string(),
            Value::Gate => format!("{} / 10", s.mic_gate),
            Value::HintDelay => format!("{:.0} s", s.hint_delay),
            Value::DrillLength => format!("{} up & down", s.drill_shifts),
        }
    }

    fn step(self, s: &mut Settings, up: bool) {
        match (self, up) {
            // Another number of strings starts in standard tuning.
            (Value::Strings, false) => {
                s.strings = s.strings.saturating_sub(1).max(*s.instrument.string_counts().start());
                s.tuning.clear();
            }
            (Value::Strings, true) => {
                s.strings = (s.strings + 1).min(*s.instrument.string_counts().end());
                s.tuning.clear();
            }
            (Value::Frets, false) => s.frets = s.frets.saturating_sub(1),
            (Value::Frets, true) => s.frets += 1,
            (Value::Gate, false) => s.mic_gate = s.mic_gate.saturating_sub(1),
            (Value::Gate, true) => s.mic_gate += 1,
            (Value::HintDelay, false) => s.hint_delay -= 1.0,
            (Value::HintDelay, true) => s.hint_delay += 1.0,
            (Value::DrillLength, false) => s.drill_shifts = s.drill_shifts.saturating_sub(1),
            (Value::DrillLength, true) => s.drill_shifts += 1,
        }
    }
}

/// A setting on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Toggle {
    #[default]
    LeftHanded,
    Microphone,
    Accidentals,
    Mute,
}

impl Toggle {
    fn get(self, s: &Settings) -> bool {
        match self {
            Toggle::LeftHanded => s.left_handed,
            Toggle::Microphone => s.microphone,
            Toggle::Accidentals => s.accidentals,
            Toggle::Mute => s.mute,
        }
    }

    fn set(self, s: &mut Settings, on: bool) {
        match self {
            Toggle::LeftHanded => s.left_handed = on,
            Toggle::Microphone => s.microphone = on,
            Toggle::Accidentals => s.accidentals = on,
            Toggle::Mute => s.mute = on,
        }
    }
}

#[derive(Component, Default, Clone, Copy)]
struct ValueLabel(Value);

/// − or + of a value.
#[derive(Component, Default, Clone, Copy)]
struct StepButton(Value, bool);

#[derive(Component, Default, Clone, Copy)]
struct ToggleControl(Toggle);

#[derive(Component, Default, Clone)]
struct InstrumentSelect;

#[derive(Component, Default, Clone)]
struct TuningSelect;

/// The chip of a string's tuning, hidden past the strings of the instrument; 0 is the lowest.
#[derive(Component, Default, Clone, Copy)]
struct StringChip(usize);

/// The note of a string in its chip.
#[derive(Component, Default, Clone, Copy)]
struct StringNote(usize);

/// The number of a string, as the guitarists count: 1 the highest.
#[derive(Component, Clone, Copy, Default)]
struct StringNumber(usize);

/// − or + on a string.
#[derive(Component, Default, Clone, Copy)]
struct Retune(usize, i8);

/// The scale of the scale lessons, as the keyboard layout of the typing: its root, its family
/// and its mode, three dropdowns on one line. Each scale keeps its own grades.
#[derive(Component, Default, Clone, Copy, PartialEq, Eq)]
enum ScaleSelect {
    #[default]
    Root,
    Family,
    Mode,
}

/// The most modes of a family: the mode dropdown has as many rows, the extra ones hidden.
const MAX_MODES: usize = 7;

fn apply(settings: &mut Settings, change: impl FnOnce(&mut Settings)) {
    change(settings);
    settings.sanitize();
    settings.save();
}

/// The Guitar tab, in the rows of the other tabs: the name, then the control.
pub fn view() -> impl Scene {
    let instruments = list_rows_from_strings(InstrumentKind::ALL.map(InstrumentKind::name), None);
    let tunings = list_rows_from_strings(TuningPreset::ALL.map(TuningPreset::name), None);
    use crate::guitar::scales::{ROOT_NAMES, ScaleFamily};
    let roots = list_rows_from_strings(ROOT_NAMES, None);
    let families = list_rows_from_strings(ScaleFamily::ALL.map(ScaleFamily::name), None);
    // Renamed for the family chosen by `sync_scale`.
    let modes = list_rows_from_strings(ScaleFamily::Major.modes().iter().copied().take(MAX_MODES), None);
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
        }
        Children [
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12) }
            Children [
                @label("Instrument") Node { min_width: px(110) }
                --
                @FeathersSelect { @options: instruments }
                Node { min_width: px(150) }
                InstrumentSelect
                on(on_instrument_change)
            ]
            --
            @stepper("Strings", Value::Strings)
            --
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12) }
            Children [
                @label("Tuning") Node { min_width: px(110) }
                --
                @FeathersSelect { @options: tunings }
                Node { min_width: px(150) }
                TuningSelect
                on(on_tuning_change)
            ]
            --
            // The strings low to high, one per line, each a semitone down or up. The lines sit
            // close together so that 8 strings do not take the whole screen.
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Start, column_gap: px(12) }
            Children [
                @label("Strings") Node { min_width: px(110), flex_shrink: 0.0, margin: UiRect::top(px(6)) }
                --
                Node { flex_direction: FlexDirection::Column, row_gap: px(2) }
                Children [
                    // As many as the most strings of an instrument, 8.
                    @string_chip(0) -- @string_chip(1) -- @string_chip(2) -- @string_chip(3)
                    -- @string_chip(4) -- @string_chip(5) -- @string_chip(6) -- @string_chip(7)
                ]
            ]
            --
            @stepper("Frets", Value::Frets)
            --
            @toggle(Toggle::LeftHanded, "Left-handed")
            --
            @toggle(Toggle::Microphone, "Microphone")
            --
            @stepper("Noise gate", Value::Gate)

            --
            @stepper("Hint after", Value::HintDelay)
            --
            @toggle(Toggle::Accidentals, "Sharps and flats in the note games")
            --
            @toggle(Toggle::Mute, "Mute the notes of Learn notes")
            --
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12) }
            Children [
                @label("Scale") Node { min_width: px(110) }
                --
                @FeathersSelect { @options: roots }
                Node { min_width: px(70) }
                ScaleSelect::Root
                on(on_scale_change)
                --
                @FeathersSelect { @options: families }
                Node { min_width: px(150) }
                ScaleSelect::Family
                on(on_scale_change)
                --
                @FeathersSelect { @options: modes }
                Node { min_width: px(200) }
                ScaleSelect::Mode
                on(on_scale_change)
            ]
            --
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12) }
            Children [
                @FeathersButton { @caption: bsn! { @caption("Reset to the defaults") } }
                on(reset)
            ]
        ]
    }
}

/// A row: the name, − the value +.
fn stepper(name: &'static str, value: Value) -> impl Scene {
    bsn! {
        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(8) }
        Children [
            @label(name) Node { min_width: px(110), margin: UiRect::right(px(4)) }
            --
            @FeathersButton { @caption: bsn! { @caption("−") } }
            StepButton({value}, false)
            on(step)
            --
            @label("") ValueLabel({value})
            Node { min_width: px(96) }
            TextLayout { justify: Justify::Center }
            --
            @FeathersButton { @caption: bsn! { @caption("+") } }
            StepButton({value}, true)
            on(step)
        ]
    }
}

fn toggle(toggle: Toggle, text: &'static str) -> impl Scene {
    bsn! {
        @FeathersCheckbox { @caption: bsn! { @caption(text) } }
        ToggleControl({toggle})
        on(on_toggle)
    }
}

/// − note +, for one string.
fn string_chip(string: usize) -> impl Scene {
    bsn! {
        Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(4) }
        StringChip({string})
        Children [
            @label_dim("") StringNumber({string})
            Node { min_width: px(22) }
            TextLayout { justify: Justify::End }
            --
            @FeathersButton { @caption: bsn! { @caption("−") } }
            Retune({string}, -1)
            on(retune)
            --
            @label("") StringNote({string})
            Node { min_width: px(40) }
            TextLayout { justify: Justify::Center }
            --
            @FeathersButton { @caption: bsn! { @caption("+") } }
            Retune({string}, 1)
            on(retune)
        ]
    }
}

fn step(activate: On<Activate>, buttons: Query<&StepButton>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    if let Ok(StepButton(value, up)) = buttons.get(activate.entity) {
        apply(&mut settings, |s| value.step(s, *up));
    }
    focus.clear();
}

fn retune(activate: On<Activate>, buttons: Query<&Retune>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    if let Ok(Retune(string, delta)) = buttons.get(activate.entity) {
        apply(&mut settings, |s| {
            if let Some(offset) = s.tuning.get_mut(*string) {
                *offset = (*offset + delta).clamp(*RETUNE_RANGE.start(), *RETUNE_RANGE.end());
            }
        });
    }
    focus.clear();
}

fn on_toggle(change: On<ValueChange<bool>>, toggles: Query<&ToggleControl>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>, mut commands: Commands) {
    if let Ok(ToggleControl(toggle)) = toggles.get(change.source) {
        if change.value {
            commands.entity(change.source).insert(Checked);
        } else {
            commands.entity(change.source).remove::<Checked>();
        }
        apply(&mut settings, |s| toggle.set(s, change.value));
    }
    focus.clear();
}

fn on_instrument_change(change: On<ValueChange<Entity>>, options: Query<&OptionIndex>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    if let Ok(option) = options.get(change.value)
        && let Some(kind) = InstrumentKind::ALL.get(option.0).copied()
        && settings.instrument != kind
    {
        // Another instrument: its default strings, in standard tuning.
        apply(&mut settings, |s| {
            s.instrument = kind;
            s.strings = kind.default_strings();
            s.tuning.clear();
        });
    }
    focus.clear();
}

fn on_tuning_change(change: On<ValueChange<Entity>>, options: Query<&OptionIndex>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    if let Ok(option) = options.get(change.value)
        && let Some(preset) = TuningPreset::ALL.get(option.0).copied()
    {
        apply(&mut settings, |s| s.tuning = preset.offsets(s.strings));
    }
    focus.clear();
}

fn reset(_: On<Activate>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    apply(&mut settings, |s| *s = Settings::for_instrument(s.instrument));
    focus.clear();
}

fn on_scale_change(change: On<ValueChange<Entity>>, selects: Query<&ScaleSelect>, options: Query<&OptionIndex>, mut settings: ResMut<Settings>, mut focus: ResMut<InputFocus>) {
    use crate::guitar::scales::ScaleFamily;
    if let (Ok(select), Ok(option)) = (selects.get(change.source), options.get(change.value)) {
        let i = option.0;
        apply(&mut settings, |s| match select {
            ScaleSelect::Root => s.scale.root = (i % 12) as u8,
            ScaleSelect::Family => {
                if let Some(family) = ScaleFamily::ALL.get(i).copied()
                    && family != s.scale.family
                {
                    s.scale.family = family;
                    s.scale.mode = 0;
                }
            }
            ScaleSelect::Mode => s.scale.mode = (i.min(s.scale.family.modes().len() - 1)) as u8,
        });
    }
    focus.clear();
}

/// The three dropdowns of the scale follow the settings: the rows chosen, the names of the modes
/// of the family, the rows past its modes hidden. A row chosen again (another family, the same
/// mode number) is chosen anew so the dropdown shows its new name.
#[allow(clippy::type_complexity)]
fn sync_scale(
    settings: Res<Settings>,
    added: Query<(), Added<ScaleSelect>>,
    selects: Query<(Entity, &ScaleSelect)>,
    children: Query<&Children>,
    rows: Query<(&OptionIndex, Has<Selected>)>,
    mut row_nodes: Query<&mut Node, With<OptionIndex>>,
    mut texts: Query<&mut Text>,
    mut last_family: Local<Option<crate::guitar::scales::ScaleFamily>>,
    mut commands: Commands,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let scale = settings.scale;
    let modes = scale.family.modes();
    let family_changed = last_family.is_some_and(|f| f != scale.family) || !added.is_empty();
    *last_family = Some(scale.family);
    for (select, kind) in &selects {
        let chosen = match kind {
            ScaleSelect::Root => scale.root as usize % 12,
            ScaleSelect::Family => crate::guitar::scales::ScaleFamily::ALL.iter().position(|f| *f == scale.family).unwrap_or(0),
            ScaleSelect::Mode => scale.mode as usize % modes.len(),
        };
        for row in children.iter_descendants(select) {
            let Ok((option, selected)) = rows.get(row) else { continue };
            let index = option.0;
            if *kind == ScaleSelect::Mode {
                if let Ok(mut node) = row_nodes.get_mut(row) {
                    let display = if index < modes.len() { Display::Flex } else { Display::None };
                    if node.display != display {
                        node.display = display;
                    }
                }
                if let Some(name) = modes.get(index) {
                    for d in children.iter_descendants(row) {
                        if let Ok(mut text) = texts.get_mut(d)
                            && text.0 != *name
                        {
                            text.0 = name.to_string();
                        }
                    }
                }
            }
            let wanted = index == chosen;
            if wanted && (!selected || (family_changed && *kind == ScaleSelect::Mode)) {
                commands.entity(row).remove::<Selected>().insert(Selected);
            } else if !wanted && selected {
                commands.entity(row).remove::<Selected>();
            }
        }
    }
}

/// The controls follow the settings: the values, the checks, the selects, the strings.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync(
    settings: Res<Settings>,
    added: Query<(), Added<ValueLabel>>,
    mut values: Query<(&ValueLabel, &mut Text), (Without<StringNote>, Without<StringNumber>)>,
    toggles: Query<(Entity, &ToggleControl, Has<Checked>)>,
    selects: Query<(Entity, Has<InstrumentSelect>), Or<(With<InstrumentSelect>, With<TuningSelect>)>>,
    children: Query<&Children>,
    rows: Query<(&OptionIndex, Has<Selected>)>,
    mut chips: Query<(&StringChip, &mut Node)>,
    mut notes: Query<(&StringNote, &mut Text), (Without<ValueLabel>, Without<StringNumber>)>,
    mut numbers: Query<(&StringNumber, &mut Text), (Without<ValueLabel>, Without<StringNote>)>,
    mut commands: Commands,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    for (ValueLabel(value), mut text) in &mut values {
        let shown = value.shown(&settings);
        if text.0 != shown {
            text.0 = shown;
        }
    }
    for (entity, ToggleControl(toggle), checked) in &toggles {
        match (toggle.get(&settings), checked) {
            (true, false) => {
                commands.entity(entity).insert(Checked);
            }
            (false, true) => {
                commands.entity(entity).remove::<Checked>();
            }
            _ => {}
        }
    }
    for (select, is_instrument) in &selects {
        let index = if is_instrument {
            InstrumentKind::ALL.iter().position(|k| *k == settings.instrument)
        } else {
            TuningPreset::matching(&settings.tuning).and_then(|p| TuningPreset::ALL.iter().position(|t| *t == p))
        };
        for row in children.iter_descendants(select) {
            if let Ok((option, selected)) = rows.get(row) {
                let wanted = Some(option.0) == index;
                if wanted && !selected {
                    commands.entity(row).insert(Selected);
                } else if !wanted && selected {
                    commands.entity(row).remove::<Selected>();
                }
            }
        }
    }
    let instrument = settings.instrument();
    let strings = instrument.strings();
    for (StringChip(string), mut node) in &mut chips {
        let display = if *string < strings { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (StringNumber(string), mut text) in &mut numbers {
        let shown = strings.saturating_sub(*string).to_string();
        if text.0 != shown {
            text.0 = shown;
        }
    }
    for (StringNote(string), mut text) in &mut notes {
        let Some(&open) = instrument.open.get(*string) else {
            continue;
        };
        let offset = settings.tuning.get(*string).copied().unwrap_or(0);
        let shown = if offset == 0 { midi_name(open) } else { format!("{} {offset:+}", midi_name(open)) };
        if text.0 != shown {
            text.0 = shown;
        }
    }
}
