use crate::image::{DecodeMode, Image, ImageError};
use ratatui_image::picker::Picker;
use std::collections::VecDeque;
use std::mem::take;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use uuid::Uuid;

const MAX_JOBS: usize = 3;

pub type JobId = Uuid;

struct QueuedJob {
    id: JobId,
    path: PathBuf,
    decode_mode: DecodeMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Priority {
    Foreground,
    Prefetch,
}

#[derive(Default)]
struct JobQueue {
    foreground: VecDeque<QueuedJob>,
    prefetch: VecDeque<QueuedJob>,
    running: usize,
}

impl JobQueue {
    fn take_next(&mut self) -> Option<QueuedJob> {
        if self.running >= MAX_JOBS {
            return None;
        }
        let job = self
            .foreground
            .pop_front()
            .or_else(|| self.prefetch.pop_front())?;
        self.running += 1;
        Some(job)
    }

    fn notify_finished(&mut self) {
        self.running -= 1;
    }
}

pub struct ImageLoadResult {
    pub id: JobId,
    pub image: Result<Image, ImageError>,
}

pub struct ImageLoader {
    picker: Arc<Picker>,
    job_queue: Arc<Mutex<JobQueue>>,
    result_tx: UnboundedSender<ImageLoadResult>,
}

impl ImageLoader {
    pub fn new(picker: Picker) -> (Self, UnboundedReceiver<ImageLoadResult>) {
        let (result_tx, result_rx) = unbounded_channel::<ImageLoadResult>();

        (
            Self {
                picker: Arc::new(picker),
                job_queue: Arc::new(Mutex::new(JobQueue::default())),
                result_tx,
            },
            result_rx,
        )
    }

    pub fn request(&mut self, priority: Priority, path: &Path, decode_mode: &DecodeMode) -> JobId {
        let id = Uuid::new_v4();

        let mut queue_guard = self
            .job_queue
            .lock()
            .expect("loader job queue mutex poisoned");

        let queue = match priority {
            Priority::Foreground => &mut queue_guard.foreground,
            Priority::Prefetch => &mut queue_guard.prefetch,
        };

        queue.push_back(QueuedJob {
            id,
            path: path.to_path_buf(),
            decode_mode: decode_mode.clone(),
        });

        drop(queue_guard);
        ImageLoader::pump(&self.job_queue, &self.picker, &self.result_tx);

        id
    }

    pub fn clear_queue(&mut self) -> Vec<JobId> {
        let mut queue_guard = self
            .job_queue
            .lock()
            .expect("loader job queue mutex poisoned");

        let foreground = take(&mut queue_guard.foreground);
        let prefetch = take(&mut queue_guard.prefetch);
        foreground
            .into_iter()
            .chain(prefetch)
            .map(|job| job.id)
            .collect()
    }

    fn pump(
        job_queue: &Arc<Mutex<JobQueue>>,
        picker: &Arc<Picker>,
        tx: &UnboundedSender<ImageLoadResult>,
    ) {
        while let Some(job) = job_queue
            .lock()
            .expect("loader job queue mutex poisoned")
            .take_next()
        {
            let job_queue = job_queue.clone();
            let picker = picker.clone();
            let tx = tx.clone();

            tokio::task::spawn_blocking(move || {
                let result = ImageLoadResult {
                    id: job.id,
                    image: Image::new(&picker, &job.path, &job.decode_mode),
                };
                let _ = tx.send(result);

                job_queue
                    .lock()
                    .expect("loader job queue mutex poisoned")
                    .notify_finished();

                ImageLoader::pump(&job_queue, &picker, &tx);
            });
        }
    }
}
