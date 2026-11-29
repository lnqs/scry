#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Position {
    pub x: u32,
    pub y: u32,
}

impl Position {
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

impl Size {
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h }
    }

    pub fn scaled(&self, percentage: u32) -> Self {
        let max_w = self.w * percentage / 100;
        let max_h = self.h * percentage / 100;

        if self.w == 0 || self.h == 0 || max_w == 0 || max_h == 0 {
            return Self::new(max_w, max_h);
        }

        if u64::from(max_w) * u64::from(self.h) <= u64::from(max_h) * u64::from(self.w) {
            Self {
                w: max_w,
                h: ((u64::from(self.h) * u64::from(max_w) + u64::from(self.w) / 2)
                    / u64::from(self.w)) as u32,
            }
        } else {
            Self {
                w: ((u64::from(self.w) * u64::from(max_h) + u64::from(self.h) / 2)
                    / u64::from(self.h)) as u32,
                h: max_h,
            }
        }
    }
}

impl TryFrom<Size> for ratatui::layout::Size {
    type Error = std::num::TryFromIntError;

    fn try_from(size: Size) -> Result<Self, Self::Error> {
        Ok(Self {
            width: size.w.try_into()?,
            height: size.h.try_into()?,
        })
    }
}

impl From<ratatui::layout::Size> for Size {
    fn from(size: ratatui::layout::Size) -> Self {
        Self {
            w: size.width.into(),
            h: size.height.into(),
        }
    }
}

impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.w, self.h)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rect {
    position: Position,
    size: Size,
}

impl Rect {
    pub fn contains(&self, position: &Position) -> bool {
        position.x >= self.position.x
            && position.x < self.position.x.saturating_add(self.size.w)
            && position.y >= self.position.y
            && position.y < self.position.y.saturating_add(self.size.h)
    }
}

impl From<ratatui::layout::Rect> for Rect {
    fn from(rect: ratatui::layout::Rect) -> Self {
        Self {
            position: Position {
                x: rect.x.into(),
                y: rect.y.into(),
            },
            size: Size {
                w: rect.width.into(),
                h: rect.height.into(),
            },
        }
    }
}
