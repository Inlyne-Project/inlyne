use super::action::{Action, VertDirection};
use super::{Key, KeyCombos, Keybindings, ModifiedKey};
use crate::opts::Config;
use crate::test_utils::log;

use winit::keyboard::{ModifiersState, NamedKey};

#[test]
fn sanity() {
    log::init();

    let config = r#"
[keybindings]
base = [
    ["ToTop", ["g", "g"]],
    ["ToBottom", { key = "g", mod = ["Shift"] }],
    ["ScrollDown", ["g", "j"]],
    ["ScrollDown", "j"],
]
"#;

    // TODO: move this to a helper somewhere
    let Config { keybindings, .. } = Config::load_from_str(config).unwrap();
    let mut key_combos = KeyCombos::new(keybindings).unwrap();

    let g: ModifiedKey = Key::Character('g').into();
    let shift = Key::Named(NamedKey::Shift).into();
    let cap_g = ModifiedKey(g.0, ModifiersState::SHIFT);
    let j = Key::Character('j').into();

    let test_vectors = [
        // Invalid combo 'gG' where the key that broke us out is a singlekey combo
        (g, None),
        (shift, None),
        (cap_g, Some(Action::ToEdge(VertDirection::Down))),
        // Valid combo 'gg' that shares a branch with 'gj'
        (g, None),
        (g, Some(Action::ToEdge(VertDirection::Up))),
        // Valid singlekey combo for a shared action
        (j, Some(Action::Scroll(VertDirection::Down))),
    ];

    for (key, maybe_action) in test_vectors {
        assert_eq!(key_combos.munch(key), maybe_action);
    }
}

// TODO(cosmic): Move this to reading from the `inlyne.default.toml` file after a bit of cleanup to
// make things less verbose
// TODO(cosmic): Consider switching the casing away from PascalCase? Maybe keep it inline with the
// rest of the config file and use kebab-case instead?
const DEFAULTS_TEMPLATE: &str = r#"
[keybindings]
base = [
    # Regular
    ["Copy", { key = "c", mod = "CTRL_OR_CMD" }],
    ["ZoomIn", { key = "=", mod = "CTRL_OR_CMD" }],
    ["ZoomOut", { key = "-", mod = "CTRL_OR_CMD" }],
    ["HistoryNext", { key = "Right", mod = "Alt" }],
    ["HistoryPrevious", { key = "Left", mod = "Alt" }],
    ["ScrollUp", "Up"],
    ["ScrollDown", "Down"],
    ["PageUp", "PageUp"],
    ["PageDown", "PageDown"],
    ["ToTop", "Home"],
    ["ToBottom", "End"],
    ["Quit", "Escape"],
    # Vim-like
    ["Copy", "y"],
    ["ScrollUp", "k"],
    ["ScrollDown", "j"],
    ["ToTop", ["g", "g"]],
    ["ToBottom", "G"],
    ["Quit", "q"],
    ["Quit", ["Z", "Z"]],
    ["Quit", ["Z", "Q"]],
    ["HistoryNext", ["b", "n"]],
    ["HistoryPrevious", ["b", "p"]],
]
"#;

#[test]
fn defaults() {
    let ctrl_or_cmd = if cfg!(target_os = "macos") {
        "Os"
    } else {
        "Ctrl"
    };
    let defaults = DEFAULTS_TEMPLATE.replace("CTRL_OR_CMD", ctrl_or_cmd);
    let Config { keybindings, .. } = Config::load_from_str(&defaults).unwrap();
    let config_defaults: Keybindings = keybindings.into();

    let internal_defaults = Keybindings(super::defaults::defaults());
    assert_eq!(config_defaults, internal_defaults);
}

/// The same shifted shortcut works on both QWERTY and QWERTZ layouts.
#[test]
fn shifted_combo_follows_keyboard_layout() {
    use winit::keyboard::{Key as LogicalKey, KeyCode};

    let config = Config::load_from_str(r#"keybindings.base = [["Copy", ["g", "Z"]]]"#)
        .expect("valid shifted shortcut");
    let mut combos = KeyCombos::new(config.keybindings).expect("unambiguous shortcut");
    let g = Key::from_input(LogicalKey::Character("g"), KeyCode::KeyG.into()).expect("G key");
    let shift = Key::from_input(
        LogicalKey::Named(NamedKey::Shift),
        KeyCode::ShiftLeft.into(),
    )
    .expect("Shift key");

    for position in [KeyCode::KeyZ, KeyCode::KeyY] {
        let z = Key::from_input(LogicalKey::Character("Z"), position.into()).expect("Z key");
        assert_eq!(combos.munch(g.into()), None);
        assert_eq!(
            combos.munch(ModifiedKey(shift, ModifiersState::SHIFT)),
            None
        );
        assert_eq!(
            combos.munch(ModifiedKey(z, ModifiersState::SHIFT)),
            Some(Action::Copy)
        );
    }
}
