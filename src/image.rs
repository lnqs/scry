use image::{DynamicImage, ImageBuffer, Rgb, RgbImage, Rgba, RgbaImage};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::path::Path;
use vips::{VipsBandFormat, VipsImage, VipsInterpretation, VipsSize};

const REDUCED_QUALITY_DIMENSIONS: (u32, u32) = (2560, 2560);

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
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum ImageQuality {
    Reduced,
    // Full, // TODO: To be used once we add zooming
}

pub struct Image {
    dimensions: (u32, u32),
    memory_usage: usize,
    file_size: u64,
    protocol: StatefulProtocol,
}

impl Image {
    pub fn new(picker: &Picker, source: &Path, quality: ImageQuality) -> Result<Self, ImageError> {
        let vips_image = match quality {
            // ImageQuality::Full => VipsImage::from_file(source)?,
            ImageQuality::Reduced => VipsImage::thumbnail_file(
                source,
                REDUCED_QUALITY_DIMENSIONS.0,
                REDUCED_QUALITY_DIMENSIONS.1,
                VipsSize::VIPS_SIZE_DOWN,
            )?,
        }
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

        let protocol = picker.new_resize_protocol(image);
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

    pub fn protocol_mut(&mut self) -> &mut StatefulProtocol {
        &mut self.protocol
    }
}
