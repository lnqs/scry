use crate::view::{PanDirection, ZoomDirection};
use crossterm::event::{KeyCode, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavigationAction {
    Quit,
    PrevImage,
    NextImage,
    CycleZoomMode,
    TogglePreserveZoom,
    Zoom(ZoomDirection),
    Pan(PanDirection),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct KeyBinding {
    action: NavigationAction,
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
    keybinding!(NavigationAction::Quit, "Quit";
        (KeyCode::Esc, KeyModifiers::NONE),
        (KeyCode::Char('q'), KeyModifiers::NONE),
        (KeyCode::Char('c'), KeyModifiers::CONTROL),
    ),
    keybinding!(NavigationAction::PrevImage, "Previous image";
        (KeyCode::Left, KeyModifiers::NONE),
        (KeyCode::Backspace, KeyModifiers::NONE),
        (KeyCode::Char('h'), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::NextImage, "Next image";
        (KeyCode::Right, KeyModifiers::NONE),
        (KeyCode::Char(' '), KeyModifiers::NONE),
        (KeyCode::Char('l'), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::CycleZoomMode, "Change zoom mode (Fit size <-> original size)";
        (KeyCode::Char('m'), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::TogglePreserveZoom, "Toggle preserve zoom on navigate";
        (KeyCode::Char('z'), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::Zoom(ZoomDirection::In), "Zoom in";
        (KeyCode::Char('+'), KeyModifiers::NONE),
        (KeyCode::Char('='), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::Zoom(ZoomDirection::Out), "Zoom out";
        (KeyCode::Char('-'), KeyModifiers::NONE),
    ),
    keybinding!(NavigationAction::Pan(PanDirection::Left), "Pan left";
        (KeyCode::Char('H'), KeyModifiers::NONE),
        (KeyCode::Left, KeyModifiers::SHIFT),
    ),
    keybinding!(NavigationAction::Pan(PanDirection::Right), "Pan right";
        (KeyCode::Char('L'), KeyModifiers::NONE),
        (KeyCode::Right, KeyModifiers::SHIFT),
    ),
    keybinding!(NavigationAction::Pan(PanDirection::Up), "Pan up";
        (KeyCode::Char('K'), KeyModifiers::NONE),
        (KeyCode::Up, KeyModifiers::SHIFT),
    ),
    keybinding!(NavigationAction::Pan(PanDirection::Down), "Pan down";
        (KeyCode::Char('J'), KeyModifiers::NONE),
        (KeyCode::Down, KeyModifiers::SHIFT),
    ),
];

pub fn action_for_key(key: KeyCode, modifiers: KeyModifiers) -> NavigationAction {
    KEYBINDINGS
        .iter()
        .find(|binding| {
            binding
                .keys
                .iter()
                .any(|k| k.code == key && k.modifiers == modifiers)
        })
        .map(|binding| binding.action)
        .unwrap_or(NavigationAction::None)
}
