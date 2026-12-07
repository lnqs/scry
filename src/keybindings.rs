use crate::view::{PanDirection, ZoomDirection};
use crossterm::event::{KeyCode, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewerInteraction {
    Quit,
    Navigate(isize),
    CycleZoomMode,
    TogglePreserveZoom,
    Zoom(ZoomDirection),
    Pan(PanDirection),
    Help,
    Delete,
    Rename,
    CopyPath,
    CopyPixels,
    Suspend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayInteraction {
    Close,
    Confirm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct KeyBinding {
    action: ViewerInteraction,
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

const VIEWER_KEYBINDINGS: &[KeyBinding] = &[
    keybinding!(ViewerInteraction::Quit, "Quit";
        (KeyCode::Esc, KeyModifiers::NONE),
        (KeyCode::Char('q'), KeyModifiers::NONE),
        (KeyCode::Char('c'), KeyModifiers::CONTROL),
    ),
    keybinding!(ViewerInteraction::Navigate(-1), "Previous image";
        (KeyCode::Left, KeyModifiers::NONE),
        (KeyCode::Backspace, KeyModifiers::NONE),
        (KeyCode::Char('h'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Navigate(1), "Next image";
        (KeyCode::Right, KeyModifiers::NONE),
        (KeyCode::Char(' '), KeyModifiers::NONE),
        (KeyCode::Char('l'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::CycleZoomMode, "Change zoom mode (Fit size <-> original size)";
        (KeyCode::Char('m'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::TogglePreserveZoom, "Toggle preserve zoom on navigate";
        (KeyCode::Char('z'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Zoom(ZoomDirection::In), "Zoom in";
        (KeyCode::Char('+'), KeyModifiers::NONE),
        (KeyCode::Char('='), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Zoom(ZoomDirection::Out), "Zoom out";
        (KeyCode::Char('-'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Pan(PanDirection::Left), "Pan left";
        (KeyCode::Char('H'), KeyModifiers::SHIFT),
        (KeyCode::Left, KeyModifiers::SHIFT),
    ),
    keybinding!(ViewerInteraction::Pan(PanDirection::Right), "Pan right";
        (KeyCode::Char('L'), KeyModifiers::SHIFT),
        (KeyCode::Right, KeyModifiers::SHIFT),
    ),
    keybinding!(ViewerInteraction::Pan(PanDirection::Up), "Pan up";
        (KeyCode::Char('K'), KeyModifiers::SHIFT),
        (KeyCode::Up, KeyModifiers::SHIFT),
    ),
    keybinding!(ViewerInteraction::Pan(PanDirection::Down), "Pan down";
        (KeyCode::Char('J'), KeyModifiers::SHIFT),
        (KeyCode::Down, KeyModifiers::SHIFT),
    ),
    keybinding!(ViewerInteraction::Help, "Show help";
        (KeyCode::Char('?'), KeyModifiers::NONE),
        (KeyCode::F(1), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Delete, "Delete image";
        (KeyCode::Char('d'), KeyModifiers::NONE),
        (KeyCode::Delete, KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::Rename, "Rename image";
        (KeyCode::Char('r'), KeyModifiers::NONE),
        (KeyCode::F(2), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::CopyPath, "Copy image path";
        (KeyCode::Char('y'), KeyModifiers::NONE),
        (KeyCode::Char('c'), KeyModifiers::NONE),
    ),
    keybinding!(ViewerInteraction::CopyPixels, "Copy image data";
        (KeyCode::Char('Y'), KeyModifiers::SHIFT),
        (KeyCode::Char('C'), KeyModifiers::SHIFT),
    ),
    keybinding!(ViewerInteraction::Suspend, "Suspend";
        (KeyCode::Char('z'), KeyModifiers::CONTROL),
    ),
];

pub fn viewer_interaction(key: KeyCode, modifiers: KeyModifiers) -> Option<ViewerInteraction> {
    VIEWER_KEYBINDINGS
        .iter()
        .find(|binding| {
            binding
                .keys
                .iter()
                .any(|k| k.code == key && k.modifiers == modifiers)
        })
        .map(|binding| binding.action)
}

pub fn modal_interaction(key: KeyCode, modifiers: KeyModifiers) -> Option<OverlayInteraction> {
    match (key, modifiers) {
        (KeyCode::Esc, KeyModifiers::NONE) => Some(OverlayInteraction::Close),
        (KeyCode::Enter, KeyModifiers::NONE) => Some(OverlayInteraction::Confirm),
        _ => None,
    }
}

pub fn help_entries() -> impl Iterator<Item = (String, &'static str)> {
    VIEWER_KEYBINDINGS.iter().map(|binding| {
        let keys = binding
            .keys
            .iter()
            .map(|key| match key.modifiers {
                KeyModifiers::NONE => format!("{}", key.code),
                _ => format!("{}+{}", key.modifiers, key.code),
            })
            .collect::<Vec<_>>()
            .join(" / ");
        (keys, binding.help)
    })
}
