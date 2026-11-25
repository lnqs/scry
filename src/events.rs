use crate::fs_watcher::FilesystemEvent;
use crate::image_loader::ImageLoadResult;
use crate::keybindings::{Interaction, interaction_for_key};
use crate::ui::UiState;
use crossterm::event::Event as TerminalEvent;

#[derive(Debug)]
pub enum Event {
    UiState(UiState),
    Interaction(Interaction),
    TerminalResize,
    ImageLoaded(ImageLoadResult),
    FilesystemChange(FilesystemEvent),
    None,
}

impl From<UiState> for Event {
    fn from(ui_state: UiState) -> Self {
        Event::UiState(ui_state)
    }
}

impl From<TerminalEvent> for Event {
    fn from(terminal_event: TerminalEvent) -> Self {
        match terminal_event {
            TerminalEvent::Key(key_event) => {
                if !key_event.is_press() {
                    return Event::None;
                }

                match interaction_for_key(key_event.code, key_event.modifiers) {
                    Some(interaction) => Event::Interaction(interaction),
                    None => Event::None,
                }
            }
            TerminalEvent::Resize(..) => Event::TerminalResize,
            _ => Event::None,
        }
    }
}

impl From<ImageLoadResult> for Event {
    fn from(image_load_result: ImageLoadResult) -> Self {
        Event::ImageLoaded(image_load_result)
    }
}

impl From<FilesystemEvent> for Event {
    fn from(filesystem_event: FilesystemEvent) -> Self {
        Event::FilesystemChange(filesystem_event)
    }
}
