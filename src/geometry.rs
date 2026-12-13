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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_preserves_aspect_and_handles_edges() {
        let cases = [
            (Size::new(200, 100), 50, Size::new(100, 50)),
            (Size::new(100, 200), 50, Size::new(50, 100)),
            (Size::new(200, 100), 100, Size::new(200, 100)),
            (Size::new(0, 100), 50, Size::new(0, 50)),
            (Size::new(100, 0), 50, Size::new(50, 0)),
        ];

        for (size, percentage, expected) in cases {
            assert_eq!(size.scaled(percentage), expected, "{size} @ {percentage}%");
        }
    }

    #[test]
    fn rect_contains_is_half_open() {
        let rect = Rect::from(ratatui::layout::Rect::new(10, 20, 5, 3));

        let cases = [
            (Position::new(10, 20), true),
            (Position::new(14, 22), true),
            (Position::new(15, 20), false),
            (Position::new(10, 23), false),
            (Position::new(9, 20), false),
        ];

        for (position, expected) in cases {
            assert_eq!(rect.contains(&position), expected, "{position:?}");
        }
    }
}
