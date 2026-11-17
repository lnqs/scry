use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::error::Error;
use std::path::Path;

pub struct Image {
    pub protocol: StatefulProtocol,
}

impl Image {
    pub fn new(picker: &Picker, source: &Path) -> Result<Self, Box<dyn Error>> {
        let decoded = image::ImageReader::open(source)?.decode()?;
        let protocol = picker.new_resize_protocol(decoded);
        Ok(Self { protocol })
    }
}
