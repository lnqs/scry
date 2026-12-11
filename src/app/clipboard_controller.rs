use super::AppState;
use arboard::Clipboard;
use image::ImageReader;

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error(transparent)]
    Clipboard(#[from] arboard::Error),

    #[error(transparent)]
    Image(#[from] image::ImageError),

    #[error(transparent)]
    Io(#[from] std::io::Error),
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
            let rgba = ImageReader::open(path)?.decode()?.into_rgba8();
            let (w, h) = rgba.dimensions();
            self.clipboard.set().image(arboard::ImageData {
                width: w as usize,
                height: h as usize,
                bytes: rgba.into_raw().into(),
            })?;
            return Ok(true);
        }

        Ok(false)
    }
}
