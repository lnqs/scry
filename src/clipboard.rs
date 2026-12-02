use image::ImageReader;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error(transparent)]
    Clipboard(#[from] arboard::Error),
}

pub struct Clipboard {
    clipboard: arboard::Clipboard,
}

impl Clipboard {
    pub fn new() -> Result<Self, ClipboardError> {
        Ok(Self {
            clipboard: arboard::Clipboard::new()?,
        })
    }

    pub fn copy_path(&mut self, path: &Path) -> Result<(), ClipboardError> {
        let abs = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        self.clipboard.set().text(abs.to_string_lossy())?;
        Ok(())
    }

    pub fn copy_image(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let rgba = ImageReader::open(path)?.decode()?.into_rgba8();
        let (w, h) = rgba.dimensions();
        self.clipboard.set().image(arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: rgba.into_raw().into(),
        })?;
        Ok(())
    }
}
