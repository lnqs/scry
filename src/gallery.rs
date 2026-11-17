use image::ImageFormat;
use std::{
    error::Error,
    fs,
    fs::read_dir,
    path::{Path, PathBuf},
};

pub struct Gallery {
    directory: PathBuf,
    files: Vec<PathBuf>,
    index: usize,
}

impl Gallery {
    pub fn new(path: &Path) -> Result<Self, Box<dyn Error>> {
        let directory = if path.is_dir() {
            path
        } else {
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
        };

        let mut instance = Self {
            directory: directory.to_path_buf(),
            files: vec![],
            index: 0,
        };

        instance.refresh()?;

        if path.is_file() {
            instance.index = instance
                .files
                .iter()
                .position(|f| fs::canonicalize(f).ok() == fs::canonicalize(path).ok())
                .unwrap_or(instance.index);
        }

        Ok(instance)
    }

    pub fn refresh(&mut self) -> Result<(), Box<dyn Error>> {
        self.files = read_dir(&self.directory)?
            .filter_map(|r| r.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .filter(|p| ImageFormat::from_path(p).is_ok_and(|f| f.can_read()))
            .collect();
        self.files.sort_unstable();
        Ok(())
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn previous(&mut self) {
        if !self.files.is_empty() {
            self.index = (self.index + self.files.len() - 1) % self.files.len();
        }
    }

    pub fn current(&self) -> Option<&Path> {
        self.files.get(self.index).map(PathBuf::as_path)
    }

    pub fn next(&mut self) {
        if !self.files.is_empty() {
            self.index = (self.index + 1) % self.files.len();
        }
    }
}
