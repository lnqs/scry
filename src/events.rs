use crate::fs_watcher::FilesystemEvent;
use crate::geometry::Position;
use crate::image_loader::ImageLoadResult;
use crate::image_viewport::{PanDirection, ZoomDirection};
use crate::keybindings::{modal_interaction, viewer_interaction};
use crate::overlay::Overlay;
use crate::ui::{MouseArea, PointerState, RenderResult};
use crossterm::event::KeyModifiers;
use crossterm::event::{Event as TerminalEvent, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use tui_input::InputRequest;
use tui_input::backend::crossterm::to_input_request;

#[derive(Debug, Clone)]
pub enum Event {
    RenderResult(RenderResult),
    PointerState(PointerState),
    ViewerInteraction(ViewerInteraction),
    OverlayInteraction(OverlayInteraction),
    InputRequest(InputRequest),
    TerminalResize,
    ImageLoaded(Box<ImageLoadResult>),
    FilesystemChange(FilesystemEvent),
    ToastExpired,
    Tick,
    None,
}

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

impl Event {
    pub fn from_render_result(render_result: RenderResult) -> Self {
        Event::RenderResult(render_result)
    }

    pub fn from_terminal(
        terminal_event: TerminalEvent,
        overlay: Option<&Overlay>,
        mouse_areas: &[MouseArea],
        pointer_state: &PointerState,
    ) -> Self {
        match terminal_event {
            TerminalEvent::Key(key_event) => {
                Self::map_terminal_key_event(key_event, terminal_event, overlay)
            }
            TerminalEvent::Mouse(mouse_event) => {
                Self::map_terminal_mouse_event(mouse_event, mouse_areas, pointer_state, overlay)
            }
            TerminalEvent::Resize(..) => Event::TerminalResize,
            _ => Event::None,
        }
    }

    pub fn from_image_loader(image_load_result: ImageLoadResult) -> Self {
        Event::ImageLoaded(Box::new(image_load_result))
    }

    pub fn from_filesystem_change(filesystem_event: FilesystemEvent) -> Self {
        Event::FilesystemChange(filesystem_event)
    }

    fn map_terminal_key_event(
        key_event: KeyEvent,
        raw_event: TerminalEvent,
        overlay: Option<&Overlay>,
    ) -> Self {
        if !key_event.is_press() {
            return Event::None;
        }

        match overlay {
            Some(_) => modal_interaction(key_event.code, key_event.modifiers)
                .map(Event::OverlayInteraction),
            _ => viewer_interaction(key_event.code, key_event.modifiers)
                .map(Event::ViewerInteraction),
        }
        .or_else(|| to_input_request(&raw_event).map(Event::InputRequest))
        .unwrap_or(Event::None)
    }

    fn map_terminal_mouse_event(
        mouse_event: MouseEvent,
        mouse_areas: &[MouseArea],
        pointer_state: &PointerState,
        overlay: Option<&Overlay>,
    ) -> Self {
        match mouse_event.kind {
            MouseEventKind::Down(..) | MouseEventKind::Up(..) => {
                Self::map_terminal_mouse_button_event(mouse_event, pointer_state)
            }
            MouseEventKind::Moved | MouseEventKind::Drag(..) => {
                Self::map_terminal_mouse_moved_event(mouse_event, mouse_areas, pointer_state)
            }
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                Self::map_terminal_mouse_scroll_event(mouse_event, overlay)
            }
            _ => Event::None,
        }
    }

    fn map_terminal_mouse_button_event(
        mouse_event: MouseEvent,
        pointer_state: &PointerState,
    ) -> Self {
        let left_pressed = match mouse_event.kind {
            MouseEventKind::Down(MouseButton::Left) => true,
            MouseEventKind::Up(MouseButton::Left) => false,
            _ => pointer_state.left_pressed(),
        };

        if pointer_state.left_pressed() != left_pressed {
            return Event::PointerState(PointerState::new(
                *pointer_state.position(),
                left_pressed,
                *pointer_state.hovered_area(),
            ));
        }

        Event::None
    }

    fn map_terminal_mouse_moved_event(
        mouse_event: MouseEvent,
        mouse_areas: &[MouseArea],
        pointer_state: &PointerState,
    ) -> Self {
        let position = Position::new(mouse_event.column.into(), mouse_event.row.into());

        let hovered_area = mouse_areas
            .iter()
            .find(|area| area.contains(&position))
            .map(|area| *area.id());

        Event::PointerState(PointerState::new(
            position,
            pointer_state.left_pressed(),
            hovered_area,
        ))
    }

    fn map_terminal_mouse_scroll_event(mouse_event: MouseEvent, overlay: Option<&Overlay>) -> Self {
        if overlay.is_some() {
            return Event::None;
        }

        match mouse_event.kind {
            MouseEventKind::ScrollUp => {
                if mouse_event.modifiers.contains(KeyModifiers::CONTROL) {
                    Event::ViewerInteraction(ViewerInteraction::Zoom(ZoomDirection::In))
                } else {
                    Event::ViewerInteraction(ViewerInteraction::Navigate(-1))
                }
            }
            MouseEventKind::ScrollDown => {
                if mouse_event.modifiers.contains(KeyModifiers::CONTROL) {
                    Event::ViewerInteraction(ViewerInteraction::Zoom(ZoomDirection::Out))
                } else {
                    Event::ViewerInteraction(ViewerInteraction::Navigate(1))
                }
            }
            _ => Event::None,
        }
    }
}
