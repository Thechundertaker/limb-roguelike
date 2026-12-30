//! What the game says about the mouse and the keyboard, said of fingers.
//! Texts that name a key stay: its button shows the same name.

use std::borrow::Cow;

/// What to say instead. Longer texts come before the shorter ones in them.
const FOR_FINGERS: &[(&str, &str)] = &[
    ("Walk with the arrow keys, the numpad or [Q W E A D Z X C],", "Walk with the arrows on the left,"),
    ("or click a tile. Take a few steps.", "or tap a tile. Take a few steps."),
    ("Press [S] or [.] to wait a turn.", "Press [S] to wait a turn."),
    ("press [F] or right-click it.", "press [F]."),
    ("Pick an attack with [1-9] or a click, then a leg with its letter or a click.", "Tap an attack, then a leg."),
    ("press the arm's letter or click it twice.", "tap the arm twice."),
    ("then press the claw's letter", "then tap the claw twice."),
    ("or click it twice. [Enter] or a click on Confirm swaps them.", "[Enter] or a tap on Confirm swaps them."),
    ("Then [3] or a click", "Then a tap"),
    ("press [>] or [Enter]", "press [Enter]"),
    ("press > or Enter", "press Enter"),
    ("Press > to see both", "Press Enter to see both"),
    ("Press a part's letter, or click it twice.", "Tap a part twice."),
    ("Press a part's letter, or click it twice, to compare.", "Tap a part twice to compare."),
    ("Letter / 2nd click compares", "A 2nd tap compares"),
    ("Click it again (or its letter)", "Tap it again"),
    ("Click it again (or press its letter)", "Tap it again"),
    ("Shift+letter / right-click: mulch a spare part", "Tap a spare part, then Sh+letter: mulch it"),
    ("Tab then right-click mulches it", "Tab, then Sh+letter mulches it"),
    ("Tab then its letter or two clicks equips it", "Tab, then two taps equip it"),
    ("Walk or click onto it", "Walk onto it"),
    ("F or right-click to aim, V or middle-click to inspect", "F to aim. Hold a finger on it and press V to inspect"),
    ("V or middle-click to inspect", "Hold one and press V to inspect"),
    ("arrows, numpad, QWE AD ZXC", "the arrows"),
    ("S . numpad 5", "S"),
    ("> or Enter", "Enter"),
    ("F, right-click", "F"),
    ("V, middle-click", "V, after holding"),
    ("Mouse over a tile", "Hold a finger on it"),
    ("Wheel, + -", "Two fingers"),
    ("Shift+letter, right-click", "Sh+letter"),
    ("its letter, click twice", "its letter, tap twice"),
    ("Wheel", "Drag"),
    ("wheel / Up / Down to see more", "drag to see more"),
    ("PgDn or wheel", "PgDn or drag"),
    ("PgDn wheel: scroll", "PgDn or drag: scroll"),
    ("Home/End wheel: scroll", "Home/End or drag: scroll"),
    ("Esc / right-click: cancel", "Esc: cancel"),
    ("Under the mouse", "Under your finger"),
    ("under the mouse", "under your finger"),
    ("The tile you point at,", "The tile you hold a finger on,"),
    (
        "Point the mouse at a creature, then press V to look at it closely.",
        "Hold a finger on a creature, then press V to look at it closely.",
    ),
    ("You see no creature there to look at.", "Hold a finger on a creature, then press V to look at it closely."),
    ("Shift+letter / right-click", "Sh+letter"),
    ("Shift+Up/Down or drag: move", "Drag: move"),
    ("Move the mouse over", "Hold a finger on"),
    ("Enter or click: choose", "Enter or tap: choose"),
    ("Shift+E", "Sh+E"),
    ("Shift+H", "Sh+H"),
    ("Shift+R", "Sh+R"),
    ("Shift+U", "Sh+U"),
    ("Shift+Tab", "Sh+Tab"),
    ("Double-click", "Double-tap"),
    ("clicks", "taps"),
    ("Click", "Tap"),
    ("click", "tap"),
];

/// `text` for a player with a finger.
fn for_fingers(text: &str) -> Cow<'_, str> {
    let mut out = Cow::Borrowed(text);
    for (mouse, finger) in FOR_FINGERS {
        if out.contains(mouse) {
            out = Cow::Owned(out.replace(mouse, finger));
        }
    }
    out
}

/// `text` as the player of this device should read it.
pub fn worded(text: &str) -> Cow<'_, str> {
    if super::on() {
        for_fingers(text)
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hints::Hint;

    #[test]
    fn no_hint_asks_a_finger_for_a_mouse() {
        for hint in Hint::ALL {
            let text = for_fingers(hint.text());
            for word in ["click", "mouse", "numpad", "Shift", "wheel"] {
                assert!(!text.contains(word), "{text}");
            }
            assert!(text.chars().count() <= 100, "{text}");
        }
    }

    #[test]
    fn no_key_list_asks_a_finger_for_a_mouse() {
        for (keys, _) in crate::ui::keys_screen::all_keys() {
            let text = for_fingers(keys);
            for word in ["click", "ouse", "numpad", "heel", "Shift", ">"] {
                assert!(!text.contains(word), "{text}");
            }
        }
    }

    #[test]
    fn other_texts_stay_as_they_are() {
        assert!(matches!(for_fingers("The rat bites your hand."), Cow::Borrowed(_)));
        assert_eq!(for_fingers("Click a loose part"), "Tap a loose part");
    }
}
