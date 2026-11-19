use crate::image::Image;
use ratatui_image::picker::Picker;
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use uuid::Uuid;

type JobId = Uuid;

pub struct ImageLoadJob {
    pub id: JobId,
}

pub struct ImageLoadResult {
    pub id: JobId,
    pub image: Result<Image, Box<dyn Error + Send + Sync>>,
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

    pub fn request(&self, path: &Path) -> ImageLoadJob {
        let id = Uuid::new_v4();
        let picker = self.picker.clone();
        let path_buf = path.to_owned();
        let channel = self.result_tx.clone();

        tokio::task::spawn_blocking(move || {
            let result = ImageLoadResult {
                id,
                image: Image::new(&picker, &path_buf),
            };
            let _ = channel.send(result);
        });

        ImageLoadJob { id }
    }
}
