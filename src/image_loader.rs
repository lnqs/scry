use crate::image::{DecodeMode, Image, ImageError};
use ratatui_image::picker::Picker;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use uuid::Uuid;

pub type JobId = Uuid;

pub struct ImageLoadResult {
    pub id: JobId,
    pub image: Result<Image, ImageError>,
}

pub struct ImageLoader {
    picker: Arc<Picker>,
    result_tx: UnboundedSender<ImageLoadResult>,
}

impl ImageLoader {
    pub fn new(picker: Picker) -> (Self, UnboundedReceiver<ImageLoadResult>) {
        let (result_tx, result_rx) = unbounded_channel::<ImageLoadResult>();

        (
            Self {
                picker: Arc::new(picker),
                result_tx,
            },
            result_rx,
        )
    }

    pub fn request(&self, path: &Path, decode_mode: &DecodeMode) -> JobId {
        let id = Uuid::new_v4();
        let picker = self.picker.clone();
        let path_buf = path.to_owned();
        let channel = self.result_tx.clone();
        let owned_decode_mode = decode_mode.clone();

        tokio::task::spawn_blocking(move || {
            let result = ImageLoadResult {
                id,
                image: Image::new(&picker, &path_buf, &owned_decode_mode),
            };
            let _ = channel.send(result);
        });

        id
    }
}
