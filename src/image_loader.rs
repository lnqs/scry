use crate::image::{DecodeMode, Image, ImageError, ImageTag};
use ratatui_image::picker::Picker;
use std::collections::{HashSet, VecDeque};
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const MAX_JOBS: usize = 3;

#[derive(Debug)]
struct QueuedJob {
    tag: ImageTag,
    path: PathBuf,
    decode_mode: DecodeMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Foreground,
    Prefetch,
}

#[derive(Debug, Default)]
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

struct RunningGuard {
    job_queue: Arc<Mutex<JobQueue>>,
    tag: ImageTag,
}

impl RunningGuard {
    pub fn new(job_queue: Arc<Mutex<JobQueue>>, tag: ImageTag) -> Self {
        Self { job_queue, tag }
    }
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.job_queue
            .lock()
            .expect("loader job queue mutex poisoned")
            .notify_finished(&self.tag);
    }
}

#[derive(Debug)]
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
            decode_mode: *decode_mode,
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
                let running_guard = RunningGuard::new(job_queue.clone(), job.tag.clone());

                let image = match catch_unwind(|| {
                    Image::new(
                        &picker,
                        &halfblock_picker,
                        &job.path,
                        &job.decode_mode,
                        job.tag.clone(),
                    )
                }) {
                    Ok(result) => result,
                    Err(panic) => {
                        let message = panic
                            .downcast_ref::<&str>()
                            .copied()
                            .map(str::to_owned)
                            .or_else(|| panic.downcast_ref::<String>().cloned())
                            .unwrap_or_else(|| "unknown panic".to_owned());
                        Err(ImageError::Panic(message))
                    }
                };

                let _ = tx.send(ImageLoadResult {
                    tag: job.tag.clone(),
                    image,
                });

                drop(running_guard);
                ImageLoader::pump(&job_queue, &picker, &halfblock_picker, &tx);
            });
        }
    }
}
