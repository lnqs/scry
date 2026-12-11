use crate::image::{ImageError, ImageTag, SharedImage};

#[derive(Debug)]
pub enum ImageState {
    Empty,
    Loading(ImageTag),
    Ready(SharedImage),
    Updating(SharedImage, ImageTag),
    Failed(ImageError),
}

impl ImageState {
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading(..))
    }
}
