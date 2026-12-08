use crate::image::ImageTag;
use crate::image::{DecodeMode, Image, ImageError};
use ratatui_image::picker::Picker;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const MAX_JOBS: usize = 3;

struct QueuedJob {
    tag: ImageTag,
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
    running: HashSet<ImageTag>,
}

impl JobQueue {
    fn take_next(&mut self) -> Option<QueuedJob> {
        if self.running.len() >= MAX_JOBS {
            return None;
        }

        loop {
            let job = self
                .foreground
                .pop_front()
                .or_else(|| self.prefetch.pop_front())?;

            if self.running.insert(job.tag.clone()) {
                return Some(job);
            }
        }
    }

    fn notify_finished(&mut self, tag: &ImageTag) {
        self.running.remove(tag);
    }
}

#[derive(Debug, Clone)]
pub struct ImageLoadResult {
    pub tag: ImageTag,
    pub image: Result<Image, ImageError>,
}

pub struct ImageLoader {
    picker: Arc<Picker>,
    halfblock_picker: Arc<Picker>,
    job_queue: Arc<Mutex<JobQueue>>,
    result_tx: UnboundedSender<ImageLoadResult>,
}

impl ImageLoader {
    pub fn new(
        picker: Picker,
        halfblock_picker: Picker,
    ) -> (Self, UnboundedReceiver<ImageLoadResult>) {
        let (result_tx, result_rx) = unbounded_channel::<ImageLoadResult>();

        (
            Self {
                picker: Arc::new(picker),
                halfblock_picker: Arc::new(halfblock_picker),
                job_queue: Arc::new(Mutex::new(JobQueue::default())),
                result_tx,
            },
            result_rx,
        )
    }

    pub fn request(
        &mut self,
        tag: &ImageTag,
        priority: Priority,
        path: &Path,
        decode_mode: &DecodeMode,
    ) {
        let mut queue = self
            .job_queue
            .lock()
            .expect("loader job queue mutex poisoned");

        if queue.running.contains(tag) {
            return;
        }
        queue.foreground.retain(|job| job.tag != *tag);
        queue.prefetch.retain(|job| job.tag != *tag);

        let lane = match priority {
            Priority::Foreground => &mut queue.foreground,
            Priority::Prefetch => &mut queue.prefetch,
        };

        lane.push_back(QueuedJob {
            tag: tag.clone(),
            path: path.to_path_buf(),
            decode_mode: decode_mode.clone(),
        });

        drop(queue);
        ImageLoader::pump(
            &self.job_queue,
            &self.picker,
            &self.halfblock_picker,
            &self.result_tx,
        );
    }

    pub fn clear_queue(&mut self) {
        let mut queue = self
            .job_queue
            .lock()
            .expect("loader job queue mutex poisoned");

        queue.foreground.clear();
        queue.prefetch.clear();
    }

    fn pump(
        job_queue: &Arc<Mutex<JobQueue>>,
        picker: &Arc<Picker>,
        halfblock_picker: &Arc<Picker>,
        tx: &UnboundedSender<ImageLoadResult>,
    ) {
        while let Some(job) = job_queue
            .lock()
            .expect("loader job queue mutex poisoned")
            .take_next()
        {
            let job_queue = job_queue.clone();
            let picker = picker.clone();
            let halfblock_picker = halfblock_picker.clone();
            let tx = tx.clone();

            tokio::task::spawn_blocking(move || {
                let result = ImageLoadResult {
                    tag: job.tag.clone(),
                    image: Image::new(
                        &picker,
                        &halfblock_picker,
                        &job.path,
                        &job.decode_mode,
                        job.tag.clone(),
                    ),
                };
                let _ = tx.send(result);

                job_queue
                    .lock()
                    .expect("loader job queue mutex poisoned")
                    .notify_finished(&job.tag);

                ImageLoader::pump(&job_queue, &picker, &halfblock_picker, &tx);
            });
        }
    }
}
