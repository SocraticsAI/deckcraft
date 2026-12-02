// Added by Socratics, 2026. See MODIFICATIONS.md.
//! The shortcut query an embedding host asks before it lets the browser act on a key.
use deckcraft_ui_egui::is_shortcut;
use egui::{Key, Modifiers};

#[test]
fn registry_and_ui_shortcuts_count() {
    let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    assert!(is_shortcut(Key::B, ctrl), "Bold");
    assert!(is_shortcut(Key::Z, ctrl), "Undo");
    assert!(is_shortcut(Key::F5, Modifiers::NONE), "Present");
    assert!(is_shortcut(Key::Comma, ctrl), "Preferences, a UI command's shortcut");
    assert!(is_shortcut(Key::Equals, ctrl), "Zoom In, a punctuation key");
    assert!(is_shortcut(Key::P, ctrl), "Print, in the UI's own key table");
    assert!(is_shortcut(Key::Num3, Modifiers::ALT), "Quick Access Toolbar item");
    assert!(!is_shortcut(Key::A, Modifiers::NONE), "plain typing");
    assert!(!is_shortcut(Key::A, Modifiers::SHIFT), "typing a capital");
    assert!(!is_shortcut(Key::Q, Modifiers::ALT | Modifiers::CTRL), "AltGr");
}
