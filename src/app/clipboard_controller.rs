use super::AppState;
use crate::geometry::Size;
use arboard::Clipboard;
use std::path::Path;
use vips::{VipsBandFormat, VipsImage, VipsInterpretation};

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error(transparent)]
    Clipboard(#[from] arboard::Error),

    #[error(transparent)]
    Image(#[from] image::ImageError),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Vips(#[from] vips::Error),

    #[error("unsupported band count for clipboard: {0}")]
    UnsupportedBands(u32),
}

pub struct ClipboardController {
    clipboard: Clipboard,
}

impl ClipboardController {
    pub fn new() -> Result<Self, ClipboardError> {
        Ok(Self {
            clipboard: Clipboard::new()?,
        })
    }

    pub fn copy_path(&mut self, state: &AppState) -> Result<bool, ClipboardError> {
        if let Some(path) = state.gallery.current() {
            let abs = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
            self.clipboard.set().text(abs.to_string_lossy())?;
            return Ok(true);
        }

        Ok(false)
    }

    pub fn copy_image(&mut self, state: &AppState) -> Result<bool, ClipboardError> {
        // Copying the image data synchronously might block the event loop for a short while.
        // This is accepted for this user-initiated operation that isn't used often to prevent the
        // code from getting more complex than needed.
        if let Some(path) = state.gallery.current() {
            let (size, data) = Self::load_image(path)?;
            self.clipboard.set().image(arboard::ImageData {
                width: size.w as usize,
                height: size.h as usize,
                bytes: data.into(),
            })?;
            return Ok(true);
        }

        Ok(false)
    }

    fn load_image(path: &Path) -> Result<(Size, Vec<u8>), ClipboardError> {
        let image = VipsImage::from_file(path)?
            .autorot()?
            .colourspace(VipsInterpretation::VIPS_INTERPRETATION_sRGB)?
            .cast(VipsBandFormat::VIPS_FORMAT_UCHAR)?;

        let image = match image.bands() {
            3 => image.bandjoin_const(&[255.0])?,
            4 => image,
            bands => return Err(ClipboardError::UnsupportedBands(bands)),
        };

        let size = Size::new(image.width(), image.height());
        let bytes = image.write_to_memory()?;
        Ok((size, bytes))
    }
}
