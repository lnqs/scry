use image::{DynamicImage, ImageBuffer, Rgb, RgbImage, Rgba, RgbaImage};
use ratatui::layout::Size;
use ratatui_image::{Resize, picker::Picker, protocol::Protocol};
use std::path::Path;
use vips::{VipsBandFormat, VipsImage, VipsInterpretation, VipsSize};

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("failed to decode image: {0}")]
    Decode(#[from] vips::Error),
    #[error("unsupported band count: {0}")]
    UnsupportedBands(u32),
    #[error("invalid image buffer")]
    InvalidBuffer,
    #[error("failed to read file metadata: {0}")]
    Metadata(#[from] std::io::Error),
    #[error("failed to setup rendering format: {0}")]
    Protocol(#[from] ratatui_image::errors::Errors),
}

impl ImageError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Decode(_) => "Couldn't open file as image",
            Self::UnsupportedBands(_) | Self::InvalidBuffer => "Unsupported or corrupted image",
            Self::Metadata(_) => "Couldn't read file",
            Self::Protocol(_) => "Couldn't display image in this terminal",
        }
    }
}

pub struct Image {
    dimensions: (u32, u32),
    memory_usage: usize,
    file_size: u64,
    protocol: Protocol,
}

impl Image {
    pub fn new(
        picker: &Picker,
        source: &Path,
        cell_width: u16,
        cell_height: u16,
    ) -> Result<Self, ImageError> {
        let font_size = picker.font_size();

        let vips_image = VipsImage::thumbnail_file(
            source,
            cell_width as u32 * font_size.width as u32,
            cell_height as u32 * font_size.height as u32,
            VipsSize::VIPS_SIZE_DOWN,
        )?
        .colourspace(VipsInterpretation::VIPS_INTERPRETATION_sRGB)?
        .cast(VipsBandFormat::VIPS_FORMAT_UCHAR)?;

        let width = vips_image.width();
        let height = vips_image.height();
        let bands = vips_image.bands();
        let pixel_data = vips_image.write_to_memory()?;

        let memory_usage = pixel_data.len();

        let image = match bands {
            3 => {
                let image: RgbImage =
                    ImageBuffer::<Rgb<u8>, Vec<u8>>::from_raw(width, height, pixel_data)
                        .ok_or(ImageError::InvalidBuffer)?;

                DynamicImage::ImageRgb8(image)
            }
            4 => {
                let image: RgbaImage =
                    ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(width, height, pixel_data)
                        .ok_or(ImageError::InvalidBuffer)?;

                DynamicImage::ImageRgba8(image)
            }
            bands => {
                return Err(ImageError::UnsupportedBands(bands));
            }
        };

        let dimensions = {
            let image = VipsImage::from_file(source)?;
            (image.width(), image.height())
        };

        let protocol =
            picker.new_protocol(image, Size::new(cell_width, cell_height), Resize::Fit(None))?;
        Ok(Self {
            dimensions,
            memory_usage,
            file_size: source.metadata()?.len(),
            protocol,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    pub fn memory_usage(&self) -> usize {
        self.memory_usage
    }

    pub fn file_size(&self) -> u64 {
        self.file_size
    }

    pub fn protocol(&self) -> &Protocol {
        &self.protocol
    }
}
