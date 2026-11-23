use crate::geometry::{Position, Size};
use image::{DynamicImage, ImageBuffer, Rgb, RgbImage, Rgba, RgbaImage};
use ratatui::layout::Size as RatatuiSize;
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
    #[error("image size conversion error: {0}")]
    IntegerConversion(#[from] std::num::TryFromIntError),
}

impl ImageError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Decode(_) => "Couldn't open file as image",
            Self::UnsupportedBands(_) | Self::InvalidBuffer => "Unsupported or corrupted image",
            Self::Metadata(_) => "Couldn't read file",
            Self::Protocol(_) => "Couldn't display image in this terminal",
            Self::IntegerConversion(_) => "Failed to parse image size",
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum DecodeMode {
    Contain {
        max_px: Size,
    },
    Region {
        /// in percent
        scale: u32,
        offset: Position,
        max_px: Size,
    },
}

pub struct Image {
    dimensions: Size,
    memory_usage: usize,
    file_size: u64,
    protocol: Protocol,
}

impl Image {
    pub fn new(
        picker: &Picker,
        source: &Path,
        decode_mode: &DecodeMode,
    ) -> Result<Self, ImageError> {
        let native_vips_image = VipsImage::from_file(source)?;
        let native_dimensions = Size::new(native_vips_image.width(), native_vips_image.height());

        let vips_image = match decode_mode {
            DecodeMode::Contain { max_px } => {
                VipsImage::thumbnail_file(source, max_px.w, max_px.h, VipsSize::VIPS_SIZE_DOWN)?
            }
            DecodeMode::Region {
                scale,
                offset,
                max_px,
            } => {
                let image = if *scale < 100 {
                    let scaled = native_dimensions.scaled(*scale);
                    VipsImage::thumbnail_file(source, scaled.w, scaled.h, VipsSize::VIPS_SIZE_DOWN)?
                } else {
                    native_vips_image.resize(*scale as f64 / 100.0, None, None)?
                };

                image.crop(
                    i32::try_from(offset.x)?,
                    i32::try_from(offset.y)?,
                    i32::try_from(image.width().min(max_px.w))?,
                    i32::try_from(image.height().min(max_px.h))?,
                )?
            }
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

        let font_size = picker.font_size();
        let cells = RatatuiSize::new(
            u16::try_from(vips_image.width() / u32::from(font_size.width))?,
            u16::try_from(vips_image.height() / u32::from(font_size.height))?,
        );
        let protocol = picker.new_protocol(image, cells, Resize::Fit(None))?;
        Ok(Self {
            dimensions: native_dimensions,
            memory_usage,
            file_size: source.metadata()?.len(),
            protocol,
        })
    }

    pub fn dimensions(&self) -> Size {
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
