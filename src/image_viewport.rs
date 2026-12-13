use crate::geometry::{Position, Size};
use crate::image::DecodeMode;

const ZOOM_STEP: i32 = 10;
const PAN_STEP: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanDirection {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageViewportUpdateContext {
    pub image_px: Size,
    pub area_cells: Size,
    pub font_size: Size,
}

impl ImageViewportUpdateContext {
    pub fn max_px(&self) -> Size {
        Size::new(
            self.font_size.w * self.area_cells.w,
            self.font_size.h * self.area_cells.h,
        )
    }

    pub fn fit_scale(&self) -> u32 {
        let area_w = self.area_cells.w * self.font_size.w;
        let area_h = self.area_cells.h * self.font_size.h;
        let scale_w = area_w * 100 / self.image_px.w;
        let scale_h = area_h * 100 / self.image_px.h;
        scale_w.min(scale_h).min(100)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageViewportDecodeContext {
    pub area_cells: Size,
    pub font_size: Size,
}

impl ImageViewportDecodeContext {
    pub fn max_px(&self) -> Size {
        Size::new(
            self.font_size.w * self.area_cells.w,
            self.font_size.h * self.area_cells.h,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomMode {
    Fit,
    Original,
    Manual(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewState {
    zoom: ZoomMode,
    default_zoom: ZoomMode,
    preserve_manual_zoom: bool,
    pan: Position,
}

impl ViewState {
    pub fn new() -> Self {
        Self {
            zoom: ZoomMode::Fit,
            default_zoom: ZoomMode::Fit,
            preserve_manual_zoom: false,
            pan: Position::default(),
        }
    }

    pub fn get_decode_mode(&self, ctx: &ImageViewportDecodeContext) -> DecodeMode {
        let max_px = ctx.max_px();

        match self.zoom {
            ZoomMode::Fit => DecodeMode::Contain { max_px },
            ZoomMode::Original => DecodeMode::Region {
                scale: 100,
                offset: self.pan,
                max_px,
            },
            ZoomMode::Manual(scale) => DecodeMode::Region {
                scale,
                offset: self.pan,
                max_px,
            },
        }
    }

    pub fn zoom(&self) -> ZoomMode {
        self.zoom
    }

    pub fn pan(&mut self, direction: PanDirection, ctx: &ImageViewportUpdateContext) {
        let scale = self.scale(ctx);

        let scaled = ctx.image_px.scaled(scale);
        let max_px = ctx.max_px();

        let max_x = scaled.w.saturating_sub(max_px.w);
        let max_y = scaled.h.saturating_sub(max_px.h);

        match direction {
            PanDirection::Left => self.pan.x = self.pan.x.saturating_sub(PAN_STEP),
            PanDirection::Right => self.pan.x = self.pan.x.saturating_add(PAN_STEP),
            PanDirection::Up => self.pan.y = self.pan.y.saturating_sub(PAN_STEP),
            PanDirection::Down => self.pan.y = self.pan.y.saturating_add(PAN_STEP),
        }

        self.pan.x = self.pan.x.min(max_x);
        self.pan.y = self.pan.y.min(max_y);
    }

    pub fn pan_by(&mut self, dx: i32, dy: i32, ctx: &ImageViewportUpdateContext) {
        let scaled = ctx.image_px.scaled(self.scale(ctx));
        let max_px = ctx.max_px();
        let max_x = scaled.w.saturating_sub(max_px.w);
        let max_y = scaled.h.saturating_sub(max_px.h);

        self.pan.x = self.pan.x.saturating_add_signed(dx).min(max_x);
        self.pan.y = self.pan.y.saturating_add_signed(dy).min(max_y);
    }

    pub fn preserve_manual_zoom(&self) -> bool {
        self.preserve_manual_zoom
    }

    pub fn cycle_zoom_mode(&mut self) {
        match self.zoom {
            ZoomMode::Fit => {
                self.zoom = ZoomMode::Original;
                self.default_zoom = ZoomMode::Original;
            }
            ZoomMode::Original | ZoomMode::Manual(..) => {
                self.zoom = ZoomMode::Fit;
                self.default_zoom = ZoomMode::Fit;
            }
        };
    }

    pub fn toggle_preserve_zoom(&mut self) {
        self.preserve_manual_zoom.toggle();
    }

    pub fn update_zoom(&mut self, direction: ZoomDirection, ctx: &ImageViewportUpdateContext) {
        let sign = match direction {
            ZoomDirection::In => 1,
            ZoomDirection::Out => -1,
        };
        let step = sign * ZOOM_STEP;
        let scale = self.scale(ctx);
        self.zoom = ZoomMode::Manual((scale.saturating_add_signed(step)).max(10));
        let scaled = ctx.image_px.scaled(self.scale(ctx));
        let max_px = ctx.max_px();

        self.pan.x = self.pan.x.min(scaled.w.saturating_sub(max_px.w));
        self.pan.y = self.pan.y.min(scaled.h.saturating_sub(max_px.h));
    }

    pub fn on_navigate(&mut self) {
        if !self.preserve_manual_zoom {
            self.zoom = self.default_zoom;
        }
        self.pan.x = 0;
        self.pan.y = 0;
    }

    fn scale(&self, ctx: &ImageViewportUpdateContext) -> u32 {
        match self.zoom {
            ZoomMode::Fit => ctx.fit_scale(),
            ZoomMode::Original => 100,
            ZoomMode::Manual(zoom) => zoom,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(image_px: Size) -> ImageViewportUpdateContext {
        ImageViewportUpdateContext {
            image_px,
            area_cells: Size::new(10, 10),
            font_size: Size::new(8, 16),
        }
    }

    fn decode_ctx() -> ImageViewportDecodeContext {
        ImageViewportDecodeContext {
            area_cells: Size::new(10, 10),
            font_size: Size::new(8, 16),
        }
    }

    fn pan_offset(state: &ViewState) -> Position {
        match state.get_decode_mode(&decode_ctx()) {
            DecodeMode::Region { offset, .. } => offset,
            DecodeMode::Contain { .. } => Position::default(),
        }
    }

    #[test]
    fn fit_scale_caps_at_100() {
        assert_eq!(ctx(Size::new(50, 50)).fit_scale(), 100);
        assert_eq!(ctx(Size::new(1000, 1000)).fit_scale(), 8);
    }

    #[test]
    fn pan_clamps_to_scaled_bounds() {
        let ctx = ctx(Size::new(1000, 1000));
        let mut state = ViewState::new();
        state.cycle_zoom_mode();

        for _ in 0..100 {
            state.pan(PanDirection::Right, &ctx);
            state.pan(PanDirection::Down, &ctx);
        }

        assert_eq!(pan_offset(&state), Position::new(920, 840));
    }

    #[test]
    fn zoom_out_floors_at_10() {
        let ctx = ctx(Size::new(50, 50));
        let mut state = ViewState::new();

        for _ in 0..20 {
            state.update_zoom(ZoomDirection::Out, &ctx);
        }

        assert_eq!(state.zoom(), ZoomMode::Manual(10));
    }

    #[test]
    fn on_navigate_resets_unless_preserve_zoom() {
        let ctx = ctx(Size::new(1000, 1000));
        let mut state = ViewState::new();
        state.update_zoom(ZoomDirection::In, &ctx);
        state.pan(PanDirection::Right, &ctx);
        state.on_navigate();
        assert_eq!(state.zoom(), ZoomMode::Fit);
        assert_eq!(pan_offset(&state), Position::default());

        state.update_zoom(ZoomDirection::In, &ctx);
        state.pan(PanDirection::Right, &ctx);
        state.toggle_preserve_zoom();
        state.on_navigate();
        assert_eq!(state.zoom(), ZoomMode::Manual(18));
        assert_eq!(pan_offset(&state), Position::default());
    }
}
