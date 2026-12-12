use crate::geometry::{Position, Size};
use image::{DynamicImage, ImageBuffer, Rgb, Rgba};
use ratatui::layout::Size as RatatuiSize;
use ratatui_image::{Resize, picker::Picker, protocol::Protocol};
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;
use vips::{VipsBandFormat, VipsImage, VipsInterpretation, VipsSize};

pub type SharedImage = Rc<Image>;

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

    #[error("panic decoding: {0}")]
    Panic(String),
}

impl ImageError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Decode(_) => "Couldn't open file as image",
            Self::UnsupportedBands(_) | Self::InvalidBuffer => "Unsupported or corrupted image",
            Self::Metadata(_) => "Couldn't read file",
            Self::Protocol(_) => "Couldn't display image in this terminal",
            Self::IntegerConversion(_) => "Failed to parse image size",
            Self::Panic(_) => "Internal error while decoding image",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImageTag {
    path: PathBuf,
    mtime: SystemTime,
    file_size: u64,
    decode_mode: DecodeMode,
}

impl ImageTag {
    pub fn from_path(path: &Path, decode_mode: &DecodeMode) -> Result<Self, ImageError> {
        let metadata = path.metadata()?;

        Ok(Self {
            path: path.to_path_buf(),
            mtime: metadata.modified()?,
            file_size: metadata.len(),
            decode_mode: *decode_mode,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

impl DecodeMode {
    fn max_px(self) -> Size {
        match self {
            Self::Contain { max_px } | Self::Region { max_px, .. } => max_px,
        }
    }
}

pub struct Image {
    tag: ImageTag,
    dimensions: Size,
    memory_usage: usize,
    file_size: u64,
    protocol: Protocol,
    halfblock_protocol: Protocol,
}

impl fmt::Debug for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Image")
            .field("dimensions", &self.dimensions)
            .field("memory_usage", &self.memory_usage)
            .field("file_size", &self.file_size)
            .field("protocol", &"<Protocol>")
            .finish()
    }
}

impl Image {
    pub fn new(
        picker: &Picker,
        halfblock_picker: &Picker,
        source: &Path,
        decode_mode: &DecodeMode,
        tag: ImageTag,
    ) -> Result<Self, ImageError> {
        let native_image = VipsImage::from_file(source)?.autorot()?;
        let dimensions = Size::new(native_image.width(), native_image.height());

        let decoded = Self::decode(native_image, source, decode_mode)?;
        let (image, pixel_len) = Self::convert_pixels(decoded)?;

        let protocol = Self::create_protocol(picker, image.clone(), decode_mode.max_px())?;
        let halfblock_protocol =
            Self::create_protocol(halfblock_picker, image, decode_mode.max_px())?;

        let memory_usage = Self::protocol_bytes(&protocol, pixel_len)
            + Self::protocol_bytes(&halfblock_protocol, pixel_len);

        Ok(Self {
            dimensions,
            memory_usage,
            file_size: source.metadata()?.len(),
            protocol,
            halfblock_protocol,
            tag,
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

    pub fn halfblock_protocol(&self) -> &Protocol {
        &self.halfblock_protocol
    }

    pub fn tag(&self) -> &ImageTag {
        &self.tag
    }

    fn decode(
        // File-loaded VipsImages own their underlying memory and have no borrowed lifetime dependencies
        native_image: VipsImage<'static>,
        source: &Path,
        decode_mode: &DecodeMode,
    ) -> Result<VipsImage<'static>, ImageError> {
        let image = match decode_mode {
            DecodeMode::Contain { max_px } => {
                VipsImage::thumbnail_file(source, max_px.w, max_px.h, VipsSize::VIPS_SIZE_DOWN)?
            }
            DecodeMode::Region {
                scale,
                offset,
                max_px,
            } => {
                let image = native_image.resize(*scale as f64 / 100.0, None, None)?;

                let width = image.width().min(max_px.w);
                let height = image.height().min(max_px.h);

                image.crop(
                    i32::try_from(offset.x)?,
                    i32::try_from(offset.y)?,
                    i32::try_from(width)?,
                    i32::try_from(height)?,
                )?
            }
        };
        Ok(image
            .colourspace(VipsInterpretation::VIPS_INTERPRETATION_sRGB)?
            .cast(VipsBandFormat::VIPS_FORMAT_UCHAR)?)
    }

    fn convert_pixels(image: VipsImage<'static>) -> Result<(DynamicImage, usize), ImageError> {
        let width = image.width();
        let height = image.height();
        let bands = image.bands();

        let pixel_data = image.write_to_memory()?;
        let pixel_len = pixel_data.len();

        let image = match bands {
            3 => {
                let image = ImageBuffer::<Rgb<u8>, Vec<u8>>::from_raw(width, height, pixel_data)
                    .ok_or(ImageError::InvalidBuffer)?;

                DynamicImage::ImageRgb8(image)
            }
            4 => {
                let image = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(width, height, pixel_data)
                    .ok_or(ImageError::InvalidBuffer)?;

                DynamicImage::ImageRgba8(image)
            }
            bands => return Err(ImageError::UnsupportedBands(bands)),
        };

        Ok((image, pixel_len))
    }

    fn create_protocol(
        picker: &Picker,
        image: DynamicImage,
        max_px: Size,
    ) -> Result<Protocol, ImageError> {
        // max_px is font_size x pane cells, used so Fit can no-op after vips
        let font_size = picker.font_size();
        let cells = RatatuiSize::new(
            u16::try_from(max_px.w / u32::from(font_size.width))?,
            u16::try_from(max_px.h / u32::from(font_size.height))?,
        );

        Ok(picker.new_protocol(image, cells, Resize::Fit(None))?)
    }

    fn protocol_bytes(protocol: &Protocol, source_pixel_bytes: usize) -> usize {
        match protocol {
            Protocol::Sixel(s) => s.data.len(),
            Protocol::ITerm2(i) => i.data.len(),
            Protocol::Halfblocks(_) => {
                let RatatuiSize { width, height } = protocol.size();
                usize::from(width)
                    * usize::from(height)
                    * std::mem::size_of::<ratatui_image::protocol::halfblocks::HalfBlock>()
            }
            // Kitty keeps a private transmit String without a public len
            Protocol::Kitty(_) => source_pixel_bytes,
        }
    }
}
