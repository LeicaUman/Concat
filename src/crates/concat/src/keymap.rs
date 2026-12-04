// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The keyboard: which chord does what, as one table Rust owns.
//!
//! The window used to spell this out twice — as `KeyBinding` blocks and
//! as a chain of `if`s in app.slint — which meant the shortcut and the
//! menu row naming it could come apart, and neither could be moved
//! without editing the .slint. Now the table is here: the defaults, the
//! resolution of a pressed chord to an action, and the overrides in
//! [`Preferences::keybinds`] that Settings › Shortcuts writes. Menus and
//! the tray ask this module how to write each label, so a rebind moves
//! the key and the words for it together.
//!
//! A chord is lower-case tokens joined by `+`, the modifiers first in a
//! fixed order and then the key: "ctrl+shift+z", "q", "space",
//! "shift+delete", "ctrl+,". "ctrl" is the platform's own primary
//! modifier — Slint's backend stands ⌘ in for Control on a Mac before
//! the event is seen, and [`crate::platform::keys`] writes it back the
//! way that platform does.
//!
//! Some keys never enter the table: the menu bar's F10 and Alt+F/E/V,
//! and the window's Ctrl+O/W/Q stay `KeyBinding`s in app.slint, ahead
//! of everything this module sees. [`reserved`] names their chords so a
//! capture in Settings is turned away rather than shadowing them.

use crate::i18n;
use crate::prefs::Preferences;

/// One action the keyboard reaches, and the chords it ships on.
///
/// The action's *name* is [`name`], not a field: the string inventory
/// that keeps en.json honest reads `t("…")` calls, and a key held as
/// data here would be dropped from it as never asked for.
pub struct Action {
    /// The verb the dispatch tables speak: "undo", "split-tool", ...
    pub id: &'static str,
    /// The chords it ships on. The first is the one the row shows; the
    /// rest are aliases one press should keep working through —
    /// Backspace deletes as Delete does, and the `+` key zooms as `=`
    /// does. An override replaces the whole list: whoever pressed one
    /// chord for an action asked for that chord, not for the aliases
    /// underneath it.
    pub defaults: &'static [&'static str],
}

/// Every action the shortcuts page lists, in the order it lists them.
pub const ACTIONS: &[Action] = &[
    // The verbs a project has from the first moment.
    Action {
        id: "save",
        defaults: &["ctrl+s"],
    },
    Action {
        id: "import",
        defaults: &["ctrl+i"],
    },
    Action {
        id: "export",
        defaults: &["ctrl+e"],
    },
    Action {
        id: "settings",
        defaults: &["ctrl+,"],
    },
    // Editing.
    Action {
        id: "undo",
        defaults: &["ctrl+z"],
    },
    Action {
        id: "redo",
        // Windows and Linux redo on Ctrl+Y as well; see [`resolve`].
        defaults: &["ctrl+shift+z"],
    },
    Action {
        id: "select-all",
        defaults: &["ctrl+a"],
    },
    Action {
        id: "copy",
        defaults: &["ctrl+c"],
    },
    Action {
        id: "paste",
        defaults: &["ctrl+v"],
    },
    Action {
        id: "duplicate",
        defaults: &["ctrl+d"],
    },
    Action {
        id: "split",
        defaults: &["ctrl+b"],
    },
    Action {
        id: "delete",
        defaults: &["delete", "backspace"],
    },
    // Shift closes the gap the deletion leaves — the ripple delete every
    // other editor has, on the key they all use for it.
    // https://github.com/jub0t/Concat/issues/106
    Action {
        id: "ripple-delete",
        defaults: &["shift+delete", "shift+backspace"],
    },
    Action {
        id: "freeze",
        defaults: &["f"],
    },
    // Delete Left and Delete Right, on Q and W: the clip under
    // the playhead loses everything before it (Q) or after it (W).
    // https://github.com/jub0t/Concat/issues/400
    Action {
        id: "delete-left",
        defaults: &["q"],
    },
    Action {
        id: "delete-right",
        defaults: &["w"],
    },
    Action {
        id: "split-tool",
        defaults: &["b"],
    },
    Action {
        id: "mute",
        defaults: &["m"],
    },
    // The hand: the pan tool, on and off, the key every editor's canvas
    // grabs with.
    Action {
        id: "pan",
        defaults: &["h"],
    },
    // The view.
    Action {
        id: "snap",
        defaults: &["n"],
    },
    Action {
        id: "preview-axis",
        defaults: &["s"],
    },
    // The full-screen preview, on the chord the phone-born editors use
    // for it; plain F is Freeze here.
    Action {
        id: "preview-full",
        defaults: &["ctrl+shift+f"],
    },
    Action {
        id: "zoom-in",
        defaults: &["ctrl+=", "ctrl+plus"],
    },
    Action {
        id: "zoom-out",
        defaults: &["ctrl+-"],
    },
    // The playhead.
    Action {
        id: "play",
        defaults: &["space"],
    },
    Action {
        id: "start",
        defaults: &["home"],
    },
    Action {
        id: "end",
        defaults: &["end"],
    },
    Action {
        id: "step-back",
        defaults: &["left"],
    },
    Action {
        id: "step-forward",
        defaults: &["right"],
    },
    // The cut before and after the playhead, on the keys Premiere and
    // Resolve give them: clip to clip without the mouse.
    Action {
        id: "prev-edit",
        defaults: &["up"],
    },
    Action {
        id: "next-edit",
        defaults: &["down"],
    },
];

/// One of the keyboard's schemes: the chords a window answers to before
/// anyone rebinds a row.
///
/// The shipped table above is the first scheme as it stands; a scheme
/// that differs names every action again, so a key it leaves out is a
/// decision written down rather than a fall-through nobody noticed.
pub struct Preset {
    /// The name the settings file keeps it by.
    pub id: &'static str,
    /// Its chords, by action id: the first is the one the row shows, the
    /// rest are aliases one press keeps working through. An action named
    /// with an empty list has no key in this scheme.
    pub chords: &'static [(&'static str, &'static [&'static str])],
}

/// The Premiere scheme: the keys an editor whose hands are Adobe's reaches
/// for. Taken from Adobe's own default table one action at a time.
///
/// Four actions are named with no chord, because Premiere has no default
/// of its own for them: its Preferences sheet opens from a menu, Frame
/// Hold is unbound, a clip's mute is unbound, and there is no preview axis
/// to hold a key. Delete keeps Backspace beside it and Zoom keeps `+`
/// beside `=`, because Premiere answers to both and an alias costs the
/// other action nothing.
const PREMIERE: &[(&str, &[&str])] = &[
    ("save", &["ctrl+s"]),
    ("import", &["ctrl+i"]),
    // Export Media, not the Ctrl+E a Final Cut hand expects.
    ("export", &["ctrl+m"]),
    ("settings", &[]),
    ("undo", &["ctrl+z"]),
    ("redo", &["ctrl+shift+z"]),
    ("select-all", &["ctrl+a"]),
    ("copy", &["ctrl+c"]),
    ("paste", &["ctrl+v"]),
    // Duplicate.
    ("duplicate", &["ctrl+shift+/"]),
    // Add Edit: the cut at the playhead.
    ("split", &["ctrl+k"]),
    // Clear, and the key beside it on the same row of the keyboard.
    ("delete", &["delete", "backspace"]),
    ("ripple-delete", &["shift+delete", "shift+backspace"]),
    ("freeze", &[]),
    // Ripple Trim Previous and Next Edit to Playhead: the same keys, the
    // same intent as the deletes that ship here.
    ("delete-left", &["q"]),
    ("delete-right", &["w"]),
    // The Razor tool. B is Premiere's Ripple Edit tool, not its blade.
    ("split-tool", &["c"]),
    ("mute", &[]),
    // The Hand.
    ("pan", &["h"]),
    // Snapping.
    ("snap", &["s"]),
    ("preview-axis", &[]),
    // Toggle Full Screen.
    ("preview-full", &["ctrl+`"]),
    ("zoom-in", &["=", "plus"]),
    ("zoom-out", &["-"]),
    ("play", &["space"]),
    ("start", &["home"]),
    ("end", &["end"]),
    ("step-back", &["left"]),
    ("step-forward", &["right"]),
    ("prev-edit", &["up"]),
    ("next-edit", &["down"]),
];

/// The schemes Settings › Shortcuts offers, the shipped one first: it names
/// no chords of its own, because it *is* [`ACTIONS`] as they ship.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "concat",
        chords: &[],
    },
    Preset {
        id: "premiere",
        chords: PREMIERE,
    },
];

/// The scheme in force. An absent or unknown name is the shipped table, so
/// a settings file written before schemes existed opens on the keys it
/// shipped with, and one naming a scheme a later release dropped falls back
/// to what always works rather than to no keys at all.
pub fn preset(prefs: &Preferences) -> &'static Preset {
    let named = prefs.shortcut_preset.as_deref().unwrap_or_default();
    PRESETS
        .iter()
        .find(|preset| preset.id == named)
        .unwrap_or(&PRESETS[0])
}

/// The scheme's id at `index`, as the settings row counts the schemes; a
/// name out of range is the shipped one rather than nothing.
pub fn preset_id(index: i32) -> &'static str {
    PRESETS
        .get(index.max(0) as usize)
        .map_or(PRESETS[0].id, |preset| preset.id)
}

/// The index of the scheme in force, for the row that shows it.
pub fn preset_index(prefs: &Preferences) -> i32 {
    let in_force = preset(prefs).id;
    PRESETS
        .iter()
        .position(|preset| preset.id == in_force)
        .unwrap_or(0) as i32
}

/// The scheme's name in the language the window speaks now: what the row
/// shows. Spelled in a literal call for the same reason [`name`] is.
pub fn preset_name(index: i32) -> String {
    match preset_id(index) {
        "premiere" => i18n::t("shortcuts.presetPremiere"),
        _ => i18n::t("shortcuts.presetConcat"),
    }
}

/// The chords `id` ships on in the scheme in force: the scheme's own list
/// when it names the action, the shipped table's when it does not.
fn shipped(prefs: &Preferences, id: &str) -> Option<&'static [&'static str]> {
    let action = action(id)?;
    let named = preset(prefs)
        .chords
        .iter()
        .find(|(named, _)| *named == id)
        .map(|(_, chords)| *chords);
    Some(named.unwrap_or(action.defaults))
}

/// The action a row and a dispatch speak, by its id.
pub fn action(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|action| action.id == id)
}

/// The action's name, in the language the window speaks now: what
/// Settings › Shortcuts puts on the row, and what the toast naming a
/// displaced action calls it. Each key is spelled in a literal call
/// because that is what `scripts/locales.py` reads when it keeps
/// en.json the inventory of the strings the source asks for — a key
/// this function looked up as data would be dropped as never asked.
/// An id no row speaks is a row with no name, which draws nothing.
pub fn name(id: &str) -> String {
    match id {
        "save" => i18n::t("studio.save"),
        "import" => i18n::t("studio.importMedia"),
        "export" => i18n::t("studio.export"),
        "settings" => i18n::t("common.settings"),
        "undo" => i18n::t("studio.undo"),
        "redo" => i18n::t("studio.redo"),
        "select-all" => i18n::t("shortcuts.selectAll"),
        "copy" => i18n::t("common.copy"),
        "paste" => i18n::t("studio.paste"),
        "duplicate" => i18n::t("studio.duplicate"),
        "split" => i18n::t("studio.splitAtPlayhead"),
        "delete" => i18n::t("common.delete"),
        "ripple-delete" => i18n::t("shortcuts.rippleDelete"),
        "freeze" => i18n::t("timelinePane.freeze"),
        "delete-left" => i18n::t("shortcuts.deleteLeft"),
        "delete-right" => i18n::t("shortcuts.deleteRight"),
        "split-tool" => i18n::t("shortcuts.splitTool"),
        "mute" => i18n::t("studio.mute"),
        "pan" => i18n::t("shortcuts.pan"),
        "snap" => i18n::t("common.snapToEdges"),
        "preview-axis" => i18n::t("shortcuts.previewAxis"),
        "preview-full" => i18n::t("previewPane.fullScreen"),
        "zoom-in" => i18n::t("common.zoomIn"),
        "zoom-out" => i18n::t("common.zoomOut"),
        "play" => i18n::t("previewPane.play"),
        "start" => i18n::t("common.goToStart"),
        "end" => i18n::t("common.goToEnd"),
        "step-back" => i18n::t("shortcuts.stepBack"),
        "step-forward" => i18n::t("shortcuts.stepForward"),
        "prev-edit" => i18n::t("shortcuts.prevEdit"),
        "next-edit" => i18n::t("shortcuts.nextEdit"),
        _ => String::new(),
    }
}

/// The chord `id` is on now: what was bound over the default, the
/// default the scheme in force gives it when nothing was, and `None` when
/// a rebind took the action's key away and left it holding none.
pub fn bound<'a>(prefs: &'a Preferences, id: &str) -> Option<&'a str> {
    match prefs.keybinds.get(id) {
        Some(custom) if custom.is_empty() => None,
        Some(custom) => Some(custom.as_str()),
        None => shipped(prefs, id).and_then(|chords| chords.first().copied()),
    }
}

/// The action's chord as this platform's menus write it — "" when the
/// action is unbound, so a menu row simply omits what there is no key
/// for.
pub fn label(prefs: &Preferences, id: &str) -> String {
    bound(prefs, id).map(display).unwrap_or_default()
}

/// Whether `chord` is what `action` currently answers to.
fn answers(prefs: &Preferences, action: &Action, chord: &str) -> bool {
    match prefs.keybinds.get(action.id) {
        Some(custom) => !custom.is_empty() && custom == chord,
        None => shipped(prefs, action.id)
            .is_some_and(|chords| chords.iter().any(|bound| *bound == chord)),
    }
}

/// Which action a pressed chord takes, overrides before the scheme's keys.
///
/// Two things resolve outside the rows: Shift steps ten frames with
/// whatever step key is bound — the variant is a rule about Shift, not
/// a binding of its own — and Ctrl+Y redoes on Windows and Linux while
/// redo still ships where it does, the way the window's old `Ctrl+Y`
/// binding did. That second one is a fact about Concat's own scheme,
/// which inherited the chord from the window; Premiere never redoes on
/// it, so the scheme there answers nothing.
pub fn resolve(prefs: &Preferences, chord: &str) -> Option<&'static str> {
    for action in ACTIONS {
        if answers(prefs, action, chord) {
            return Some(action.id);
        }
    }
    if let Some(base) = chord.strip_prefix("shift+") {
        let held = ACTIONS.iter().find(|action| answers(prefs, action, base));
        match held.map(|action| action.id) {
            Some("step-back") => return Some("step-back-10"),
            Some("step-forward") => return Some("step-forward-10"),
            _ => {}
        }
    }
    if !cfg!(target_os = "macos")
        && chord == "ctrl+y"
        && preset(prefs).id == "concat"
        && !prefs.keybinds.contains_key("redo")
    {
        return Some("redo");
    }
    None
}

/// Binds `chord` to `id`, taking it from whoever held it: a chord is
/// one action's, so the loser is left with none — its row reads "—" and
/// its Reset puts it back. Binding an action to one of the chords the
/// scheme in force gives it clears the override rather than recording it,
/// so the row reads as shipped until something moves it. Returns the
/// action that lost the chord, if any.
pub fn bind(prefs: &mut Preferences, id: &str, chord: &str) -> Option<&'static str> {
    action(id)?;
    let mut lost = None;
    for other in ACTIONS {
        if other.id != id && answers(prefs, other, chord) {
            prefs.keybinds.insert(other.id.to_owned(), String::new());
            lost = Some(other.id);
        }
    }
    let ships = shipped(prefs, id).is_some_and(|chords| chords.iter().any(|own| *own == chord));
    if ships {
        prefs.keybinds.remove(id);
    } else {
        prefs.keybinds.insert(id.to_owned(), chord.to_owned());
    }
    lost
}

/// Forgets the override on `id`, taking the chord the scheme in force
/// gives it back from whoever holds it now. Returns the action that lost
/// it, if any.
pub fn reset(prefs: &mut Preferences, id: &str) -> Option<&'static str> {
    action(id)?;
    prefs.keybinds.remove(id);
    let default = shipped(prefs, id)?.first().copied()?;
    let mut lost = None;
    for other in ACTIONS {
        if other.id != id && answers(prefs, other, default) {
            prefs.keybinds.insert(other.id.to_owned(), String::new());
            lost = Some(other.id);
        }
    }
    lost
}

/// Forgets every override: the scheme in force, exactly as it ships.
pub fn reset_all(prefs: &mut Preferences) {
    prefs.keybinds.clear();
}

/// The chords that are not the table's to give: the menu bar's own keys
/// and the window's, which stay `KeyBinding`s in app.slint ahead of
/// anything this module sees. A capture that asks for one is turned
/// away, because a binding that fired first would make the new
/// shortcut a lie.
pub fn reserved(chord: &str) -> bool {
    // Ctrl+O and Ctrl+W are the window's everywhere; the rest only hold
    // where their bindings are enabled — a Mac's menus and quit are the
    // system's own.
    let apple = cfg!(target_os = "macos");
    matches!(chord, "ctrl+o" | "ctrl+w")
        || (!apple && matches!(chord, "ctrl+q" | "f10" | "alt+f" | "alt+e" | "alt+v"))
}

/// The chord the key event makes, or `None` when the press is no chord:
/// a modifier waiting for its key, the Super key or a Mac's physical
/// Control — Slint hands those over as Meta, and nobody binds them —
/// text that is not one character, or a key this table does not name.
pub fn chord(text: &str, shift: bool, alt: bool, control: bool, meta: bool) -> Option<String> {
    if meta {
        return None;
    }
    let mut chars = text.chars();
    let key = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if is_modifier(key) {
        return None;
    }
    let name = if let Some(named) = named(key) {
        named
    } else if key == '+' {
        // `+` is Shift on most layouts, and the press meant the key
        // whether Shift was held or not — the way `Control + Plus`
        // matched either.
        "plus".to_owned()
    } else if key.is_control() {
        // Control characters the platform sends as text: not keys a
        // person binds.
        return None;
    } else {
        // Lower-cased, so Caps Lock leaves the letters alone.
        key.to_lowercase().to_string()
    };
    let mut chord = String::new();
    if control {
        chord.push_str("ctrl+");
    }
    if alt {
        chord.push_str("alt+");
    }
    if shift && name != "plus" {
        chord.push_str("shift+");
    }
    chord.push_str(&name);
    Some(chord)
}

/// Whether the character is a modifier holding out for the key it
/// modifies: those arrive as key events of their own before it.
fn is_modifier(key: char) -> bool {
    use slint::platform::Key;
    [
        Key::Shift,
        Key::ShiftR,
        Key::Control,
        Key::ControlR,
        Key::Alt,
        Key::AltGr,
        Key::Meta,
        Key::MetaR,
    ]
    .iter()
    .any(|modifier| char::from(*modifier) == key)
}

/// The chord's name for a key that is not a letter or a mark: Slint's
/// own special keys as the lower-cased word the table spells them with.
fn named(key: char) -> Option<String> {
    use slint::platform::Key;
    let name = match key {
        k if k == char::from(Key::Space) => "space",
        k if k == char::from(Key::Delete) => "delete",
        k if k == char::from(Key::Backspace) => "backspace",
        k if k == char::from(Key::Home) => "home",
        k if k == char::from(Key::End) => "end",
        k if k == char::from(Key::UpArrow) => "up",
        k if k == char::from(Key::DownArrow) => "down",
        k if k == char::from(Key::LeftArrow) => "left",
        k if k == char::from(Key::RightArrow) => "right",
        k if k == char::from(Key::Return) => "return",
        k if k == char::from(Key::Escape) => "escape",
        k if k == char::from(Key::Tab) => "tab",
        k if k == char::from(Key::F1) => "f1",
        k if k == char::from(Key::F2) => "f2",
        k if k == char::from(Key::F3) => "f3",
        k if k == char::from(Key::F4) => "f4",
        k if k == char::from(Key::F5) => "f5",
        k if k == char::from(Key::F6) => "f6",
        k if k == char::from(Key::F7) => "f7",
        k if k == char::from(Key::F8) => "f8",
        k if k == char::from(Key::F9) => "f9",
        k if k == char::from(Key::F10) => "f10",
        k if k == char::from(Key::F11) => "f11",
        k if k == char::from(Key::F12) => "f12",
        _ => return None,
    };
    Some(name.to_owned())
}

/// The chord as this platform writes it: "Ctrl+Shift+Z" where that is
/// how it is written, ⇧⌘Z where it is not — through the same
/// [`crate::platform::keys`] the menus use, so a row and a menu never
/// spell one shortcut two ways.
pub fn display(chord: &str) -> String {
    let tokens: Vec<&str> = chord.split('+').filter(|token| !token.is_empty()).collect();
    let Some((key, modifiers)) = tokens.split_last() else {
        return String::new();
    };
    // The two delete keys: ⌫ and ⇧⌫ on a Mac, Del and Shift+Del
    // elsewhere, which is the name each platform's own menus use.
    if *key == "delete" && modifiers.iter().all(|modifier| *modifier == "shift") {
        return crate::platform::delete_key(modifiers.contains(&"shift"));
    }
    let mut parts: Vec<String> = modifiers
        .iter()
        .map(|modifier| match *modifier {
            "ctrl" => "Control".to_owned(),
            "alt" => "Alt".to_owned(),
            "shift" => "Shift".to_owned(),
            "meta" => "Meta".to_owned(),
            // A hand-edited settings.json can say anything; show it.
            other => other.to_owned(),
        })
        .collect();
    parts.push(key_part(key));
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let rendered = crate::platform::keys(&parts);
    if rendered.is_empty() {
        // `from_parts` took no part of it: spell it plainly rather than
        // draw an empty chip in the row.
        parts.join("+")
    } else {
        rendered
    }
}

/// The key's spelling in `@keys` syntax. Letters and marks are
/// themselves — the parser takes a single lower-cased character as a
/// literal — but a key the platform gives a name wants that name, and
/// one whose name is its own character wants the character.
fn key_part(key: &str) -> String {
    if let Some(number) = key.strip_prefix('f')
        && let Ok(number) = number.parse::<u8>()
        && (1..=12).contains(&number)
    {
        return format!("F{number}");
    }
    match key {
        "space" => "Space",
        "delete" => "Delete",
        "backspace" => "Backspace",
        "home" => "Home",
        "end" => "End",
        "up" => "UpArrow",
        "down" => "DownArrow",
        "left" => "LeftArrow",
        "right" => "RightArrow",
        "return" => "Return",
        "escape" => "Escape",
        "tab" => "Tab",
        "plus" => "+",
        other => other,
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A pair of keys as the window would hand them over: the text and
    /// the modifiers as Slint reports them after the platform's own
    /// remapping of ⌘ and Control.
    fn press(text: &str, shift: bool, control: bool) -> Option<String> {
        chord(text, shift, false, control, false)
    }

    #[test]
    fn a_chord_is_built_from_the_text_and_the_modifiers() {
        assert_eq!(press("z", false, true).as_deref(), Some("ctrl+z"));
        assert_eq!(press("Z", true, true).as_deref(), Some("ctrl+shift+z"));
        // Caps Lock presses an upper-case letter with no Shift held:
        // the letters stay themselves.
        assert_eq!(press("Q", false, false).as_deref(), Some("q"));
        assert_eq!(press(",", false, true).as_deref(), Some("ctrl+,"));
    }

    #[test]
    fn the_keys_that_are_not_chords_build_nothing() {
        // The Super key, and a Mac's physical Control — both arrive as
        // Meta — and a modifier holding out for its key.
        assert_eq!(chord("z", false, false, true, true), None);
        assert_eq!(chord("z", true, false, false, true), None);
        assert_eq!(
            chord(
                &char::from(slint::platform::Key::Control).to_string(),
                false,
                false,
                false,
                false
            ),
            None
        );
        assert_eq!(
            chord(
                &char::from(slint::platform::Key::Shift).to_string(),
                true,
                false,
                false,
                false
            ),
            None
        );
        // Text that is not one key.
        assert_eq!(chord("", false, false, false, false), None);
        assert_eq!(chord("ab", false, false, false, false), None);
    }

    #[test]
    fn the_special_keys_name_themselves() {
        assert_eq!(press(" ", false, false).as_deref(), Some("space"));
        assert_eq!(
            press(
                &char::from(slint::platform::Key::Delete).to_string(),
                false,
                false
            )
            .as_deref(),
            Some("delete")
        );
        assert_eq!(
            press(
                &char::from(slint::platform::Key::Delete).to_string(),
                true,
                false
            )
            .as_deref(),
            Some("shift+delete")
        );
        assert_eq!(
            press(
                &char::from(slint::platform::Key::LeftArrow).to_string(),
                true,
                false
            )
            .as_deref(),
            Some("shift+left")
        );
        assert_eq!(
            press(
                &char::from(slint::platform::Key::Home).to_string(),
                false,
                false
            )
            .as_deref(),
            Some("home")
        );
        assert_eq!(
            press(
                &char::from(slint::platform::Key::F10).to_string(),
                false,
                false
            )
            .as_deref(),
            Some("f10")
        );
    }

    #[test]
    fn the_plus_key_zooms_whether_shift_was_held_or_not() {
        assert_eq!(press("+", true, true).as_deref(), Some("ctrl+plus"));
        assert_eq!(press("+", false, true).as_deref(), Some("ctrl+plus"));
        assert_eq!(press("=", false, true).as_deref(), Some("ctrl+="));
    }

    #[test]
    fn the_defaults_resolve_to_their_actions() {
        let prefs = Preferences::default();
        // Delete Left and Right; E is nobody's.
        assert_eq!(resolve(&prefs, "q"), Some("delete-left"));
        assert_eq!(resolve(&prefs, "w"), Some("delete-right"));
        assert_eq!(resolve(&prefs, "e"), None);
        assert_eq!(resolve(&prefs, "ctrl+shift+z"), Some("redo"));
        assert_eq!(resolve(&prefs, "backspace"), Some("delete"));
        assert_eq!(resolve(&prefs, "shift+delete"), Some("ripple-delete"));
        assert_eq!(resolve(&prefs, "left"), Some("step-back"));
        assert_eq!(resolve(&prefs, "ctrl+plus"), Some("zoom-in"));
        assert_eq!(resolve(&prefs, "ctrl+="), Some("zoom-in"));
        assert_eq!(resolve(&prefs, "ctrl+,"), Some("settings"));
        // Unmapped, so nothing takes it.
        assert_eq!(resolve(&prefs, "ctrl+h"), None);
        assert_eq!(resolve(&prefs, "shift+q"), None);
    }

    #[test]
    fn shift_steps_ten_frames_with_whatever_key_steps() {
        let prefs = Preferences::default();
        assert_eq!(resolve(&prefs, "shift+left"), Some("step-back-10"));
        assert_eq!(resolve(&prefs, "shift+right"), Some("step-forward-10"));
        // A step key rebound: the ten follow it. J was nobody's.
        let mut prefs = prefs;
        assert_eq!(bind(&mut prefs, "step-back", "j"), None);
        assert_eq!(resolve(&prefs, "j"), Some("step-back"));
        assert_eq!(resolve(&prefs, "shift+j"), Some("step-back-10"));
    }

    #[test]
    fn ctrl_y_redoes_where_the_platform_redoes_that_way() {
        let found = resolve(&Preferences::default(), "ctrl+y");
        assert_eq!(
            found,
            if cfg!(target_os = "macos") {
                None
            } else {
                Some("redo")
            }
        );
        // The alias is the default's: rebind redo and it goes with it.
        let mut prefs = Preferences::default();
        prefs.keybinds.insert("redo".into(), "ctrl+r".into());
        assert_eq!(resolve(&prefs, "ctrl+y"), None);
    }

    #[test]
    fn a_rebind_moves_the_chord_and_leaves_the_loser_none() {
        let mut prefs = Preferences::default();
        // Mute ships on M; taking M for Delete Left leaves mute none.
        assert_eq!(bind(&mut prefs, "delete-left", "m"), Some("mute"));
        assert_eq!(resolve(&prefs, "m"), Some("delete-left"));
        assert_eq!(bound(&prefs, "mute"), None);
        assert_eq!(resolve(&prefs, "q"), None);
        // The override is what is stored, not the whole table.
        assert_eq!(
            prefs.keybinds,
            [
                ("delete-left".to_owned(), "m".to_owned()),
                ("mute".to_owned(), String::new())
            ]
            .into_iter()
            .collect::<BTreeMap<_, _>>()
        );
    }

    /// A rebind and the action it left keyless are what the prefs file
    /// keeps, and the window resolves the same keys after a restart.
    #[test]
    fn a_rebind_survives_the_prefs_file() {
        let mut prefs = Preferences::default();
        assert_eq!(bind(&mut prefs, "delete-right", "e"), None);
        assert_eq!(bind(&mut prefs, "delete-left", "ctrl+shift+q"), None);
        assert_eq!(bind(&mut prefs, "split", "m"), Some("mute"));
        let text = serde_json::to_string(&prefs).unwrap();
        let back: Preferences = serde_json::from_str(&text).unwrap();
        assert_eq!(resolve(&back, "e"), Some("delete-right"));
        assert_eq!(resolve(&back, "w"), None);
        assert_eq!(resolve(&back, "ctrl+shift+q"), Some("delete-left"));
        assert_eq!(resolve(&back, "q"), None);
        assert_eq!(resolve(&back, "m"), Some("split"));
        assert_eq!(bound(&back, "mute"), None);
        assert_eq!(resolve(&back, "ctrl+b"), None);
    }

    #[test]
    fn binding_an_action_back_to_its_default_clears_the_override() {
        let mut prefs = Preferences::default();
        // `bind` hands back whoever lost the chord, and nobody held
        // Ctrl+Shift+S: None here is "no one to take it from".
        bind(&mut prefs, "save", "ctrl+shift+s");
        assert!(prefs.keybinds.contains_key("save"));
        bind(&mut prefs, "save", "ctrl+s");
        assert!(!prefs.keybinds.contains_key("save"));
        assert_eq!(bound(&prefs, "save"), Some("ctrl+s"));
    }

    #[test]
    fn reset_takes_the_shipped_chord_back() {
        let mut prefs = Preferences::default();
        // Delete Left took M from mute, leaving mute none.
        assert_eq!(bind(&mut prefs, "delete-left", "m"), Some("mute"));
        assert_eq!(bound(&prefs, "mute"), None);
        assert_eq!(bound(&prefs, "delete-left"), Some("m"));
        // Mute's own Reset puts M back where it ships, taking it off
        // Delete Left — a chord is one action's, and mute is the
        // action it belongs to.
        assert_eq!(reset(&mut prefs, "mute"), Some("delete-left"));
        assert_eq!(bound(&prefs, "mute"), Some("m"));
        assert_eq!(bound(&prefs, "delete-left"), None);
        // Delete Left's Reset returns it to Q, which nobody holds, so
        // there is no loser to name.
        assert_eq!(reset(&mut prefs, "delete-left"), None);
        assert_eq!(bound(&prefs, "delete-left"), Some("q"));
        assert_eq!(bound(&prefs, "mute"), Some("m"));
        reset_all(&mut prefs);
        assert!(prefs.keybinds.is_empty());
    }

    #[test]
    fn the_windows_own_chords_are_reserved() {
        assert!(reserved("ctrl+o"));
        assert!(reserved("ctrl+w"));
        // W alone is Delete Right's, not the window's.
        assert!(!reserved("w"));
        assert!(!reserved("ctrl+z"));
        assert!(!reserved("alt+m"));
        if cfg!(not(target_os = "macos")) {
            assert!(reserved("f10"));
            assert!(reserved("alt+f"));
            assert!(reserved("ctrl+q"));
        }
    }

    #[test]
    fn every_default_displays_the_way_the_platform_writes_it() {
        for action in ACTIONS {
            for default in action.defaults {
                let shown = display(default);
                assert!(!shown.is_empty(), "{default} displays as nothing");
            }
        }
        let undo = display("ctrl+z");
        assert!(undo.to_lowercase().contains('z'), "{undo}");
        // Ctrl+Z on Windows and Linux, ⌘Z on a Mac, where Slint's Control
        // is the command key.
        assert!(undo.contains("Ctrl") || undo.contains('⌘'), "{undo}");
        let ripple = display("shift+delete");
        assert!(!ripple.is_empty(), "the ripple delete displays as nothing");
        // A row for an action with no chord reads "" for its menu and
        // "—" where the row draws one.
        assert_eq!(display(""), "");
    }

    /// Two actions shipping on one chord would make one of them a lie:
    /// the table resolves the first it finds, and the other would never
    /// fire.
    #[test]
    fn no_two_actions_ship_on_the_same_chord() {
        let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
        for action in ACTIONS {
            for default in action.defaults {
                if let Some(owner) = seen.insert(default, action.id) {
                    panic!("{default} ships for both {owner} and {}", action.id);
                }
            }
        }
    }

    /// A row with no name would draw an empty line where the action's
    /// word belongs, and a name missing from en.json would read as its
    /// own key.
    #[test]
    fn every_action_has_a_name() {
        for action in ACTIONS {
            let named = name(action.id);
            assert!(!named.is_empty(), "{} has no name", action.id);
            assert!(
                !named.starts_with("shortcuts."),
                "{}'s name is a key",
                action.id
            );
        }
    }

    /// The Premiere scheme, as a settings file that chose it would.
    fn premiere() -> Preferences {
        let mut prefs = Preferences::default();
        prefs.shortcut_preset = Some("premiere".to_owned());
        prefs
    }

    /// The Premiere scheme's keys land on the actions they were given to,
    /// the four Premiere has no key for answer nothing, and the keys
    /// Concat ships on that Premiere spells differently are free.
    #[test]
    fn the_premiere_scheme_binds_the_keys_it_promises() {
        let prefs = premiere();
        assert_eq!(resolve(&prefs, "ctrl+k"), Some("split"));
        assert_eq!(resolve(&prefs, "c"), Some("split-tool"));
        assert_eq!(resolve(&prefs, "s"), Some("snap"));
        assert_eq!(resolve(&prefs, "ctrl+m"), Some("export"));
        assert_eq!(resolve(&prefs, "ctrl+shift+/"), Some("duplicate"));
        assert_eq!(resolve(&prefs, "="), Some("zoom-in"));
        assert_eq!(resolve(&prefs, "-"), Some("zoom-out"));
        assert_eq!(resolve(&prefs, "ctrl+`"), Some("preview-full"));
        // Clear keeps the key beside it, as Premiere answers to both.
        assert_eq!(resolve(&prefs, "backspace"), Some("delete"));
        assert_eq!(resolve(&prefs, "shift+backspace"), Some("ripple-delete"));
        // What the scheme moved off the keys Concat ships them on.
        assert_eq!(resolve(&prefs, "ctrl+b"), None);
        assert_eq!(resolve(&prefs, "b"), None);
        assert_eq!(resolve(&prefs, "ctrl+e"), None);
        assert_eq!(resolve(&prefs, "n"), None);
        assert_eq!(resolve(&prefs, "ctrl+,"), None);
        // The four Premiere has no default of its own for.
        assert_eq!(bound(&prefs, "settings"), None);
        assert_eq!(bound(&prefs, "freeze"), None);
        assert_eq!(bound(&prefs, "mute"), None);
        assert_eq!(bound(&prefs, "preview-axis"), None);
        assert_eq!(resolve(&prefs, "f"), None);
        assert_eq!(resolve(&prefs, "m"), None);
    }

    #[test]
    fn ctrl_y_redoes_only_in_the_scheme_that_ships_it() {
        assert_eq!(preset(&premiere()).id, "premiere");
        assert_eq!(resolve(&premiere(), "ctrl+y"), None);
        assert_eq!(
            resolve(&Preferences::default(), "ctrl+y"),
            if cfg!(target_os = "macos") {
                None
            } else {
                Some("redo")
            }
        );
    }

    /// Every scheme names every action: a key missing from one is a
    /// decision, and an action missing from one is an oversight.
    #[test]
    fn every_scheme_names_every_action() {
        for preset in PRESETS {
            if preset.chords.is_empty() {
                // The shipped scheme is ACTIONS itself.
                continue;
            }
            for action in ACTIONS {
                assert!(
                    preset.chords.iter().any(|(named, _)| *named == action.id),
                    "{} is not named in {}",
                    action.id,
                    preset.id
                );
            }
            for (named, _) in preset.chords {
                assert!(action(named).is_some(), "{} names no such action", named);
            }
        }
    }

    /// Two actions on one chord in a scheme would make one of them a lie.
    #[test]
    fn no_scheme_binds_one_chord_twice() {
        for preset in PRESETS {
            let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
            for (id, chords) in preset.chords {
                for chord in *chords {
                    if let Some(owner) = seen.insert(*chord, *id) {
                        panic!("{chord} is both {owner}'s and {id}'s in {}", preset.id);
                    }
                }
            }
        }
    }

    /// Reset under a scheme returns that scheme's chord, not the shipped
    /// one: a Premiere hand who moves Snapping off S and resets gets S.
    #[test]
    fn reset_puts_back_the_schemes_chord() {
        let mut prefs = premiere();
        assert_eq!(bind(&mut prefs, "snap", "ctrl+alt+s"), None);
        assert_eq!(bound(&prefs, "snap"), Some("ctrl+alt+s"));
        assert_eq!(reset(&mut prefs, "snap"), None);
        assert_eq!(bound(&prefs, "snap"), Some("s"));
        // A scheme's blank row stays blank: there is no chord to go back to.
        assert_eq!(reset(&mut prefs, "mute"), None);
        assert_eq!(bound(&prefs, "mute"), None);
    }

    /// Binding an action to one of the scheme's own aliases clears the
    /// override, the way binding to the first chord does.
    #[test]
    fn a_schemes_alias_is_its_default_too() {
        let mut prefs = premiere();
        bind(&mut prefs, "delete", "f");
        assert!(prefs.keybinds.contains_key("delete"));
        bind(&mut prefs, "delete", "backspace");
        assert!(!prefs.keybinds.contains_key("delete"));
        assert_eq!(bound(&prefs, "delete"), Some("delete"));
    }

    /// The scheme rides the settings file, and a name no release knows
    /// falls back to the shipped keys rather than to none at all.
    #[test]
    fn the_scheme_survives_the_prefs_file() {
        let prefs = premiere();
        let text = serde_json::to_string(&prefs).unwrap();
        assert!(text.contains("premiere"), "{text}");
        let back: Preferences = serde_json::from_str(&text).unwrap();
        assert_eq!(resolve(&back, "ctrl+k"), Some("split"));
        assert_eq!(preset_index(&back), 1);

        let mut unknown = Preferences::default();
        unknown.shortcut_preset = Some("resolve".to_owned());
        assert_eq!(preset_index(&unknown), 0);
        assert_eq!(resolve(&unknown, "ctrl+b"), Some("split"));
    }

    /// Every scheme has a name to show, and an index out of range reads
    /// as the shipped one.
    #[test]
    fn every_scheme_has_a_name() {
        for index in 0..PRESETS.len() as i32 {
            let named = preset_name(index);
            assert!(!named.is_empty(), "{index} has no name");
            assert!(!named.starts_with("shortcuts."), "{index}'s name is a key");
        }
        assert_eq!(preset_name(-1), preset_name(0));
        assert_eq!(preset_name(99), preset_name(0));
    }
}
