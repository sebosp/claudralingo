//! A small reader of ZMK keymap bindings, enough for the keymaps of the supported keyboards:
//! `&kp KEY`, `AS(KEY)` (the auto shift hold-tap of the Typeractive keymaps), `&mo LAYER`,
//! `&trans` and `&bt`. The key codes are the US ones of `dt-bindings/zmk/keys.h`.
use crate::layout::{KeyPos, KeySpec, Output, Row, Special};

/// What a key does on a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binding {
    /// Types the key of the layer below, `&trans`.
    Trans,
    /// `&none`, or a behavior this reader does not know.
    None,
    Char(Output),
    Special(Special),
    /// A hold-tap, `&lt 1 SPACE` or the home row mod `&mt LSHIFT A`: the layer or the modifier
    /// held, and the tap.
    HoldTap(Special, Tap),
}

/// The tap of a hold-tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tap {
    Char(Output),
    Special(Special),
}

enum Code {
    Char(char),
    Special(Special),
}

fn code(name: &str) -> Option<Code> {
    use Special::*;
    if name.len() == 1 && name.chars().all(|c| c.is_ascii_uppercase()) {
        return name.chars().next().map(|c| Code::Char(c.to_ascii_lowercase()));
    }
    if let Some(digit) = name.strip_prefix('N').filter(|d| d.len() == 1 && d.chars().all(|c| c.is_ascii_digit())) {
        return digit.chars().next().map(Code::Char);
    }
    let c = match name {
        "SQT" | "SINGLE_QUOTE" | "APOS" => '\'',
        "DQT" | "DOUBLE_QUOTES" => '"',
        "DOT" | "PERIOD" => '.',
        "COMMA" => ',',
        "FSLH" | "SLASH" => '/',
        "BSLH" | "BACKSLASH" => '\\',
        "GRAVE" => '`',
        "TILDE" => '~',
        "MINUS" | "KP_MINUS" => '-',
        "UNDER" | "UNDERSCORE" => '_',
        "EQUAL" => '=',
        "PLUS" | "KP_PLUS" => '+',
        "LBKT" | "LEFT_BRACKET" => '[',
        "RBKT" | "RIGHT_BRACKET" => ']',
        "LBRC" | "LEFT_BRACE" => '{',
        "RBRC" | "RIGHT_BRACE" => '}',
        "LPAR" | "LEFT_PARENTHESIS" => '(',
        "RPAR" | "RIGHT_PARENTHESIS" => ')',
        "COLON" => ':',
        "SEMI" | "SEMICOLON" => ';',
        "EXCL" | "EXCLAMATION" => '!',
        "AT" | "AT_SIGN" => '@',
        "HASH" | "POUND" => '#',
        "DLLR" | "DOLLAR" => '$',
        "PRCNT" | "PERCENT" => '%',
        "CARET" => '^',
        "AMPS" | "AMPERSAND" => '&',
        "ASTRK" | "STAR" | "ASTERISK" | "KP_MULTIPLY" => '*',
        "PIPE" => '|',
        "QMARK" | "QUESTION" => '?',
        "LT" | "LESS_THAN" => '<',
        "GT" | "GREATER_THAN" => '>',
        _ => {
            return Some(Code::Special(match name {
                "SPACE" | "SPC" => Space,
                "RET" | "ENTER" | "RETURN" => Enter,
                "BSPC" | "BACKSPACE" => Backspace,
                "TAB" => Tab,
                "ESC" | "ESCAPE" => Escape,
                "DEL" | "DELETE" => Delete,
                "INS" | "INSERT" => Insert,
                "HOME" => Home,
                "END" => End,
                "PG_UP" | "PAGE_UP" => PageUp,
                "PG_DN" | "PAGE_DOWN" => PageDown,
                "LEFT" | "LEFT_ARROW" => Left,
                "RIGHT" | "RIGHT_ARROW" => Right,
                "UP" | "UP_ARROW" => Up,
                "DOWN" | "DOWN_ARROW" => Down,
                "LCTL" | "LCTRL" | "RCTL" | "RCTRL" | "LEFT_CONTROL" | "RIGHT_CONTROL" => Ctrl,
                "LALT" | "RALT" | "LEFT_ALT" | "RIGHT_ALT" => Alt,
                "LGUI" | "RGUI" | "LEFT_GUI" | "RIGHT_GUI" | "LCMD" | "RCMD" | "LWIN" | "RWIN" => Super,
                "LSHFT" | "LSHIFT" | "RSHFT" | "RSHIFT" | "LEFT_SHIFT" | "RIGHT_SHIFT" => Shift,
                "CAPS" | "CAPSLOCK" => Caps,
                f if f.len() <= 3 && f.starts_with('F') && f[1..].parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)) => {
                    Function(f[1..].parse().unwrap_or(1))
                }
                _ => return None,
            }));
        }
    };
    Some(Code::Char(c))
}

/// The character typed with shift on a US layout.
pub fn us_shift(c: char) -> char {
    const PAIRS: [(char, char); 21] = [
        ('1', '!'), ('2', '@'), ('3', '#'), ('4', '$'), ('5', '%'), ('6', '^'), ('7', '&'),
        ('8', '*'), ('9', '('), ('0', ')'), ('-', '_'), ('=', '+'), ('[', '{'), (']', '}'),
        ('\\', '|'), (';', ':'), ('\'', '"'), (',', '<'), ('.', '>'), ('/', '?'), ('`', '~'),
    ];
    if c.is_ascii_lowercase() {
        return c.to_ascii_uppercase();
    }
    PAIRS.iter().find(|(lo, _)| *lo == c).map_or(c, |(_, up)| *up)
}

fn binding(code: Option<Code>, auto_shift: bool) -> Binding {
    match code {
        Some(Code::Char(c)) if auto_shift => Binding::Char(Output { lo: c, up: us_shift(c) }),
        Some(Code::Char(c)) => Binding::Char(Output { lo: c, up: c }),
        Some(Code::Special(s)) => Binding::Special(s),
        None => Binding::None,
    }
}

/// A key code with a modifier function: `LS(EQUAL)` types `+`; the other modifiers (`LC(C)`)
/// make a shortcut, not a character.
fn key_param(param: &str, kp_shifts: bool) -> Binding {
    if let Some((function, inner)) = param.split_once('(') {
        let inner = inner.trim_end_matches(')');
        return match function {
            "LS" | "RS" | "LSHFT" | "RSHFT" => match code(inner) {
                Some(Code::Char(c)) => Binding::Char(Output { lo: us_shift(c), up: us_shift(c) }),
                _ => Binding::None,
            },
            _ => Binding::None,
        };
    }
    binding(code(param), kp_shifts)
}

/// The modifier or the layer held by a hold-tap: `LSHIFT`, `LCTRL`... or a layer number.
fn hold_param(param: &str) -> Option<Special> {
    if let Ok(layer) = param.parse() {
        return Some(Special::Layer(layer));
    }
    match code(param)? {
        Code::Special(s @ (Special::Ctrl | Special::Alt | Special::Super | Special::Shift)) => Some(s),
        _ => None,
    }
}

/// A hold-tap: its tap, with the layer or the modifier held. A hold that is the tap shifted
/// (`&as LS(A) A`) is the auto shift.
fn hold_tap(hold: &str, tap: &str, kp_shifts: bool) -> Binding {
    if let Some(inner) = hold.strip_prefix("LS(").and_then(|h| h.strip_suffix(')'))
        && inner == tap
    {
        return binding(code(tap), true);
    }
    let tapped = key_param(tap, kp_shifts);
    match hold_param(hold) {
        Some(held) => match tapped {
            Binding::Char(out) => Binding::HoldTap(held, Tap::Char(out)),
            Binding::Special(s) => Binding::HoldTap(held, Tap::Special(s)),
            other => other,
        },
        None => tapped,
    }
}

/// What a keymap file declares besides its layers: the macros (`#define AS(k) &as LS(k) k`)
/// and the number of parameters of its own behaviors (`#binding-cells`).
#[derive(Debug, Default, Clone)]
pub struct Definitions {
    /// A function-like macro and whether it shifts on hold, the auto shift.
    macros: Vec<(String, bool)>,
    /// A behavior label and its number of parameters.
    cells: Vec<(String, usize)>,
}

impl Definitions {
    pub fn of(text: &str) -> Definitions {
        let mut defs = Definitions::default();
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("#define")
                && let Some((name, body)) = rest.trim().split_once('(')
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                defs.macros.push((name.to_string(), body.contains("LS(")));
            }
        }
        // `label: name { ... #binding-cells = <2>; ...}`
        let mut search = 0;
        while let Some(found) = text[search..].find("#binding-cells") {
            let at = search + found;
            search = at + 1;
            let Some(open) = text[..at].rfind('{') else { continue };
            let header = text[..open].rsplit(['\n', ';', '{', '}']).next().unwrap_or("").trim();
            let label = header.split_once(':').map_or(header, |(label, _)| label).trim();
            let cells = text[at..].split('<').nth(1).and_then(|n| n.split('>').next()).and_then(|n| n.trim().parse().ok());
            if let Some(cells) = cells {
                defs.cells.push((label.to_string(), cells));
            }
        }
        defs
    }

    /// `AS(Q)`: a macro of the file, or the `AS` of the Typeractive keymaps.
    fn macro_call<'a>(&self, token: &'a str) -> Option<(bool, &'a str)> {
        let (name, rest) = token.split_once('(')?;
        let inner = rest.strip_suffix(')')?;
        let shifts = if name == "AS" { true } else { self.macros.iter().find(|(m, _)| m == name)?.1 };
        Some((shifts, inner))
    }

    /// The parameters a behavior takes, `None` when it is not known.
    fn arity(&self, behavior: &str, first: Option<&str>) -> Option<usize> {
        Some(match behavior {
            "trans" | "none" | "caps_word" | "key_repeat" | "bootloader" | "sys_reset" | "studio_unlock" => 0,
            "kp" | "mo" | "sk" | "sl" | "to" | "tog" | "out" | "ext_power" | "rgb_ug" | "bl" | "kt" | "mkp" | "msc" | "mmv" => 1,
            "lt" | "mt" => 2,
            "bt" => {
                if first == Some("BT_SEL") || first == Some("BT_DISC") {
                    2
                } else {
                    1
                }
            }
            other => self.cells.iter().find(|(label, _)| label == other)?.1,
        })
    }
}

/// The bindings of a layer, in the order of the keys.
pub fn parse_bindings(layer: &str) -> Vec<Binding> {
    parse_bindings_with(layer, false)
}

/// With `kp_shifts`, a keyboard with Shift keys: `&kp N1` types `!` with Shift.
pub fn parse_bindings_with(layer: &str, kp_shifts: bool) -> Vec<Binding> {
    parse_bindings_of(layer, kp_shifts, &Definitions::default())
}

/// One binding per key: a behavior (`&lt 1 SPACE`) with its parameters, or a macro (`AS(Q)`).
pub fn parse_bindings_of(layer: &str, kp_shifts: bool, defs: &Definitions) -> Vec<Binding> {
    // The keys: the tokens of each behavior with its parameters.
    let mut keys: Vec<Vec<&str>> = Vec::new();
    for token in layer.split_whitespace() {
        let full = keys.last().is_none_or(|key| {
            let head = key[0];
            match head.strip_prefix('&') {
                Some(behavior) => defs.arity(behavior, key.get(1).copied()).is_some_and(|n| key.len() > n),
                None => true,
            }
        });
        match keys.last_mut() {
            Some(key) if !token.starts_with('&') && !(full && defs.macro_call(token).is_some()) => key.push(token),
            _ => keys.push(vec![token]),
        }
    }
    keys.iter()
        .map(|key| {
            let params = &key[1..];
            let Some(behavior) = key[0].strip_prefix('&') else {
                return match defs.macro_call(key[0]) {
                    Some((shifts, inner)) => binding(code(inner), shifts || kp_shifts),
                    None => Binding::None,
                };
            };
            match (behavior, params) {
                ("kp", [k]) => key_param(k, kp_shifts),
                ("mo" | "to" | "tog" | "sl", [n]) => n.parse().map_or(Binding::None, |n| Binding::Special(Special::Layer(n))),
                ("sk", [m]) => hold_param(m).map_or(Binding::None, Binding::Special),
                ("trans", []) => Binding::Trans,
                ("bt", ["BT_SEL", n]) => n.parse().map_or(Binding::None, |n| Binding::Special(Special::Bluetooth(n))),
                ("bt", ["BT_CLR"]) => Binding::Special(Special::BluetoothClear),
                ("lt" | "mt", [hold, tap]) => hold_tap(hold, tap, kp_shifts),
                // A hold-tap of the file, as the auto shift `&as LS(A) A` or home row mods.
                (_, [hold, tap]) => hold_tap(hold, tap, kp_shifts),
                _ => Binding::None,
            }
        })
        .collect()
}

/// The key `index` of the layers, `&trans` types what the base layer types.
pub fn key_spec(layers: &[Vec<Binding>], index: usize, finger: u8, row: Row, left: bool, pos: KeyPos) -> KeySpec {
    let base = layers[0].get(index).copied().unwrap_or(Binding::None);
    let resolved: Vec<Binding> = layers
        .iter()
        .map(|layer| match layer.get(index).copied().unwrap_or(Binding::None) {
            Binding::Trans => base,
            b => b,
        })
        .collect();
    let output = |b: &Binding| match b {
        Binding::Char(out) | Binding::HoldTap(_, Tap::Char(out)) => Some(*out),
        _ => None,
    };
    let special = |b: &Binding| match b {
        Binding::Special(s) | Binding::HoldTap(_, Tap::Special(s)) => Some(*s),
        _ => None,
    };
    KeySpec {
        outputs: resolved.iter().map(output).collect(),
        special: special(&base),
        layer_specials: resolved.iter().enumerate().map(|(l, b)| if l > 0 { special(b) } else { None }).collect(),
        hold: if let Binding::HoldTap(held, _) = base { Some(held) } else { None },
        inherited: layers.iter().map(|layer| layer.get(index) == Some(&Binding::Trans)).collect(),
        finger,
        row,
        left,
        pos,
    }
}

/// The span of the node `compatible = "zmk,keymap"`, from its `{` to its `}`.
fn keymap_node(text: &str) -> Option<(usize, usize)> {
    let compatible = text.find("\"zmk,keymap\"")?;
    let open = text[..compatible].rfind('{')?;
    let mut depth = 0;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((open, open + i));
                }
            }
            _ => {}
        }
    }
    None
}

/// The layers of a `.keymap` file of ZMK: the `bindings` of its layers in order, and their
/// names, `display-name` or the name of the node.
pub fn parse_keymap(text: &str) -> Vec<(String, Vec<Binding>)> {
    // Without the comments.
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("/*") {
            rest = after.find("*/").map_or("", |end| &after[end + 2..]);
        } else if rest.starts_with("//") {
            rest = rest.find('\n').map_or("", |end| &rest[end..]);
        } else {
            let c = rest.chars().next().unwrap_or(' ');
            clean.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    let kp_shifts = !clean.contains("AS(");
    let defs = Definitions::of(&clean);
    // The layers are the nodes of the keymap node: not the `bindings` of the behaviors, the
    // macros or the combos.
    let (from, to) = keymap_node(&clean).unwrap_or((0, clean.len()));
    let clean = &clean[..to];
    let mut layers = Vec::new();
    let mut search = from;
    while let Some(found) = clean[search..].find("bindings") {
        let at = search + found;
        search = at + "bindings".len();
        // A property `bindings = <...>`, not the sensor bindings nor `dt-bindings`.
        let before = clean[..at].chars().next_back();
        let is_property = before.is_none_or(char::is_whitespace) && clean[search..].trim_start().starts_with('=');
        if !is_property {
            continue;
        }
        let Some(open) = clean[at..].find('<').map(|o| at + o + 1) else {
            break;
        };
        let Some(close) = clean[open..].find('>').map(|c| open + c) else {
            break;
        };
        // The name: the display-name of the node, else the node.
        let node_start = clean[..at].rfind('{').unwrap_or(0);
        let header = &clean[..node_start];
        let node = header.split_whitespace().last().unwrap_or("layer").to_string();
        let body = &clean[node_start..at];
        let name = body
            .find("display-name")
            .and_then(|d| body[d..].split('"').nth(1))
            .map(str::to_string)
            .unwrap_or(node);
        layers.push((name, parse_bindings_of(&clean[open..close], kp_shifts, &defs)));
        search = close;
    }
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behaviors_take_their_parameters() {
        let keys = parse_bindings("&lt 1 SPACE &mt LSHIFT A &kp LS(EQUAL) &kp LC(C) &sk LSHIFT &kp F1 &to 2 &none &kp B");
        let char = |c| Output { lo: c, up: c };
        assert_eq!(
            keys,
            vec![
                Binding::HoldTap(Special::Layer(1), Tap::Special(Special::Space)),
                Binding::HoldTap(Special::Shift, Tap::Char(char('a'))),
                Binding::Char(char('+')),
                Binding::None,
                Binding::Special(Special::Shift),
                Binding::Special(Special::Function(1)),
                Binding::Special(Special::Layer(2)),
                Binding::None,
                Binding::Char(char('b')),
            ]
        );
    }

    #[test]
    fn the_behaviors_and_macros_of_the_file() {
        let text = "#define AS(keycode) &as LS(keycode) keycode
            #define HM(m, k) &hm m k
            / { behaviors {
                as: auto_shift { compatible = \"zmk,behavior-hold-tap\"; #binding-cells = <2>; bindings = <&kp>, <&kp>; };
                hm: homerow_mods { compatible = \"zmk,behavior-hold-tap\"; #binding-cells = <2>; bindings = <&kp>, <&kp>; };
              };
              combos { compatible = \"zmk,combos\"; esc { key-positions = <0 1>; bindings = <&kp ESC>; }; };
              keymap { compatible = \"zmk,keymap\";
                base { bindings = < AS(Q) &hm LCTRL A &as LS(F1) F1 &mo 1 >; };
                lower_layer { display-name = \"Lower\"; bindings = < &kp N1 &trans &trans &trans >; };
              };
            };";
        let layers = parse_keymap(text);
        assert_eq!(layers.len(), 2);
        assert_eq!(layers[1].0, "Lower");
        assert_eq!(
            layers[0].1,
            vec![
                Binding::Char(Output { lo: 'q', up: 'Q' }),
                Binding::HoldTap(Special::Ctrl, Tap::Char(Output { lo: 'a', up: 'a' })),
                Binding::Special(Special::Function(1)),
                Binding::Special(Special::Layer(1)),
            ]
        );
    }

    #[test]
    fn bindings() {
        let b = parse_bindings("AS(Q) &kp LCTL &mo 1 &trans &bt BT_SEL 2 &bt BT_CLR AS(N1) &kp KP_MULTIPLY");
        assert_eq!(
            b,
            vec![
                Binding::Char(Output { lo: 'q', up: 'Q' }),
                Binding::Special(Special::Ctrl),
                Binding::Special(Special::Layer(1)),
                Binding::Trans,
                Binding::Special(Special::Bluetooth(2)),
                Binding::Special(Special::BluetoothClear),
                Binding::Char(Output { lo: '1', up: '!' }),
                Binding::Char(Output { lo: '*', up: '*' }),
            ]
        );
    }
}
