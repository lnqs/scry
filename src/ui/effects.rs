use crate::overlay::OverlayPhase;
use crate::ui::toaster::Toaster;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;
use std::collections::HashMap;
use std::time::Duration;
use tachyonfx::{
    CellFilter, Effect, EffectManager, EffectTimer, Interpolatable, Interpolation, Motion, fx,
};

const TOAST_MS: u32 = 220;
const DIALOG_MS: u32 = 220;
const UNPAINTED: Color = Color::Rgb(255, 192, 203);

#[derive(Debug)]
pub struct Effects {
    effect_managers: HashMap<&'static str, EffectManager<&'static str>>,
}

impl Effects {
    pub const FPS: u64 = 30;
    pub const FRAME_DELTA_MS: u64 = 1000 / Effects::FPS;

    pub fn new() -> Self {
        Self {
            effect_managers: HashMap::new(),
        }
    }

    pub fn any_running(&self) -> bool {
        self.effect_managers
            .values()
            .any(|manager| manager.is_running())
    }

    pub fn render_toast(
        &mut self,
        toaster: Toaster,
        duration: Duration,
        frame: &mut Frame,
        area: Rect,
    ) -> bool {
        let phase = toaster.toast().phase();
        if phase == OverlayPhase::Open {
            frame.render_widget(toaster, area);
            return false;
        }

        let frame_buf = frame.buffer_mut();
        let mut offscreen_buf = Buffer::empty(area);

        toaster.render(area, &mut offscreen_buf);

        let manager = self.effect_managers.entry("toast").or_default();

        let duration = Self::ensure_phase_effect(manager, "overlay", duration, || match phase {
            OverlayPhase::Opening => Some(Self::toast_show(area)),
            OverlayPhase::Closing => Some(Self::toast_hide(area)),
            OverlayPhase::Open => None,
        });

        let offscreen_area = *offscreen_buf.area();
        manager.process_effects(duration, &mut offscreen_buf, offscreen_area);
        Self::copy_buffer_region(&offscreen_buf, frame_buf, area, UNPAINTED);

        !manager.is_running()
    }

    pub fn render_overlay(
        &mut self,
        overlay: impl Widget,
        phase: OverlayPhase,
        duration: Duration,
        frame: &mut Frame,
        area: Rect,
    ) -> bool {
        if phase == OverlayPhase::Open {
            frame.render_widget(overlay, area);
            return false;
        }

        let frame_buf = frame.buffer_mut();
        let manager = self.effect_managers.entry("overlay").or_default();

        let duration = Self::ensure_phase_effect(manager, "overlay", duration, || {
            let behind = Self::snapshot_region(frame_buf, area);
            match phase {
                OverlayPhase::Opening => Some(Self::overlay_show(behind, area)),
                OverlayPhase::Closing => Some(Self::overlay_hide(behind, area)),
                OverlayPhase::Open => None,
            }
        });

        overlay.render(area, frame_buf);
        manager.process_effects(duration, frame_buf, area);

        !manager.is_running()
    }

    fn ensure_phase_effect(
        manager: &mut EffectManager<&'static str>,
        key: &'static str,
        duration: Duration,
        build: impl FnOnce() -> Option<Effect>,
    ) -> Duration {
        if manager.is_running() {
            return duration;
        }
        match build() {
            Some(effect) => {
                manager.add_unique_effect(key, effect);
                Duration::ZERO
            }
            None => duration,
        }
    }

    fn snapshot_region(src: &Buffer, area: Rect) -> Buffer {
        let mut snap = Buffer::empty(area);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                snap[(x, y)] = src[(x, y)].clone();
            }
        }
        snap
    }

    fn copy_buffer_region(src: &Buffer, dst: &mut Buffer, area: Rect, transparency: Color) {
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let cell = src[(x, y)].clone();
                if cell.bg != transparency {
                    dst[(x, y)] = cell;
                }
            }
        }
    }

    fn toast_show(area: Rect) -> Effect {
        fx::slide_in(
            Motion::DownToUp,
            2,
            0,
            UNPAINTED,
            (TOAST_MS, Interpolation::QuadOut),
        )
        .with_filter(CellFilter::Area(area))
        .with_area(area)
    }

    fn toast_hide(area: Rect) -> Effect {
        fx::slide_out(
            Motion::UpToDown,
            2,
            0,
            UNPAINTED,
            (TOAST_MS, Interpolation::QuadIn),
        )
        .with_filter(CellFilter::Area(area))
        .with_area(area)
    }

    fn overlay_show(behind: Buffer, area: Rect) -> Effect {
        Self::overlay_fade(
            behind,
            area,
            EffectTimer::from_ms(DIALOG_MS, Interpolation::QuadOut),
        )
    }

    fn overlay_hide(behind: Buffer, area: Rect) -> Effect {
        Self::overlay_fade(
            behind,
            area,
            EffectTimer::from_ms(DIALOG_MS, Interpolation::QuadIn).reversed(),
        )
    }

    fn overlay_fade(behind: Buffer, area: Rect, timer: EffectTimer) -> Effect {
        fx::effect_fn(behind, timer, |behind, ctx, cells| {
            let alpha = ctx.alpha(); // already eased
            for (pos, cell) in cells {
                let Some(bg_cell) = behind.cell(pos) else {
                    continue;
                };

                if alpha <= 0.0 {
                    *cell = bg_cell.clone();
                    continue;
                }
                if alpha >= 1.0 {
                    continue; // leave fully rendered overlay
                }

                // keep overlay glyph; low alpha hides it (fg ≈ bg)
                cell.set_fg(bg_cell.fg.lerp(&cell.fg, alpha));
                cell.set_bg(bg_cell.bg.lerp(&cell.bg, alpha));
            }
        })
        .with_filter(CellFilter::Area(area))
        .with_area(area)
    }
}
