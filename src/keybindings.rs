use crate::view::{PanDirection, ZoomDirection};
use crossterm::event::{KeyCode, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interaction {
    Quit,
    Navigate(isize),
    CycleZoomMode,
    TogglePreserveZoom,
    Zoom(ZoomDirection),
    Pan(PanDirection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct KeyBinding {
    action: Interaction,
    keys: &'static [Key],
    help: &'static str,
}

macro_rules! keybinding {
    ($action:expr, $help:literal; $(($code:expr, $modifiers:expr)),+ $(,)?) => {
        KeyBinding {
            action: $action,
            help: $help,
            keys: &[
                $(
                    Key {
                        code: $code,
                        modifiers: $modifiers,
                    }
                ),+
            ],
        }
    };
}

const KEYBINDINGS: &[KeyBinding] = &[
    keybinding!(Interaction::Quit, "Quit";
        (KeyCode::Esc, KeyModifiers::NONE),
        (KeyCode::Char('q'), KeyModifiers::NONE),
        (KeyCode::Char('c'), KeyModifiers::CONTROL),
    ),
    keybinding!(Interaction::Navigate(-1), "Previous image";
        (KeyCode::Left, KeyModifiers::NONE),
        (KeyCode::Backspace, KeyModifiers::NONE),
        (KeyCode::Char('h'), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::Navigate(1), "Next image";
        (KeyCode::Right, KeyModifiers::NONE),
        (KeyCode::Char(' '), KeyModifiers::NONE),
        (KeyCode::Char('l'), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::CycleZoomMode, "Change zoom mode (Fit size <-> original size)";
        (KeyCode::Char('m'), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::TogglePreserveZoom, "Toggle preserve zoom on navigate";
        (KeyCode::Char('z'), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::Zoom(ZoomDirection::In), "Zoom in";
        (KeyCode::Char('+'), KeyModifiers::NONE),
        (KeyCode::Char('='), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::Zoom(ZoomDirection::Out), "Zoom out";
        (KeyCode::Char('-'), KeyModifiers::NONE),
    ),
    keybinding!(Interaction::Pan(PanDirection::Left), "Pan left";
        (KeyCode::Char('H'), KeyModifiers::SHIFT),
        (KeyCode::Left, KeyModifiers::SHIFT),
    ),
    keybinding!(Interaction::Pan(PanDirection::Right), "Pan right";
        (KeyCode::Char('L'), KeyModifiers::SHIFT),
        (KeyCode::Right, KeyModifiers::SHIFT),
    ),
    keybinding!(Interaction::Pan(PanDirection::Up), "Pan up";
        (KeyCode::Char('K'), KeyModifiers::SHIFT),
        (KeyCode::Up, KeyModifiers::SHIFT),
    ),
    keybinding!(Interaction::Pan(PanDirection::Down), "Pan down";
        (KeyCode::Char('J'), KeyModifiers::SHIFT),
        (KeyCode::Down, KeyModifiers::SHIFT),
    ),
];

pub fn interaction_for_key(key: KeyCode, modifiers: KeyModifiers) -> Option<Interaction> {
    KEYBINDINGS
        .iter()
        .find(|binding| {
            binding
                .keys
                .iter()
                .any(|k| k.code == key && k.modifiers == modifiers)
        })
        .map(|binding| binding.action)
}
