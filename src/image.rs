use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::error::Error;
use std::path::{Path, PathBuf};

pub struct Image {
    source: PathBuf,
    dimensions: (u32, u32),
    file_size: u64,
    protocol: StatefulProtocol,
}

impl Image {
    pub fn new(picker: &Picker, source: &Path) -> Result<Self, Box<dyn Error>> {
        let decoded = image::ImageReader::open(source)?.decode()?;
        let dimensions = (decoded.width(), decoded.height());
        let protocol = picker.new_resize_protocol(decoded);
        Ok(Self {
            source: source.to_path_buf(),
            dimensions,
            file_size: source.metadata()?.len(),
            protocol,
        })
    }

    pub fn source(&self) -> &Path {
        self.source.as_path()
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    pub fn file_size(&self) -> u64 {
        self.file_size
    }

    pub fn protocol_mut(&mut self) -> &mut StatefulProtocol {
        &mut self.protocol
    }
}
