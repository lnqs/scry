use std::{
    fs,
    fs::read_dir,
    path::{Path, PathBuf},
};
use vips::VipsImage;

#[derive(Debug, thiserror::Error)]
pub enum GalleryError {
    #[error("failed to read directory: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Gallery {
    directory: PathBuf,
    files: Vec<PathBuf>,
    index: usize,
}

impl Gallery {
    pub fn new(path: &Path) -> Result<Self, GalleryError> {
        if !path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{}", path.display()),
            )
            .into());
        }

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

    pub fn refresh(&mut self) -> Result<(), GalleryError> {
        self.files = read_dir(&self.directory)?
            .filter_map(|r| r.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .filter(|p| VipsImage::from_file(p).is_ok())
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

    pub fn select_previous(&mut self) {
        if let Some(index) = self.index_at_offset(-1) {
            self.index = index;
        }
    }

    pub fn select_next(&mut self) {
        if let Some(index) = self.index_at_offset(1) {
            self.index = index;
        }
    }

    pub fn current(&self) -> Option<&Path> {
        self.files.get(self.index).map(PathBuf::as_path)
    }

    pub fn peek_at_offset(&self, offset: isize) -> Option<&Path> {
        match self.index_at_offset(offset) {
            Some(index) => self.files.get(index).map(PathBuf::as_path),
            None => None,
        }
    }

    fn index_at_offset(&self, offset: isize) -> Option<usize> {
        let len = isize::try_from(self.files.len()).ok()?;
        if len == 0 {
            return None;
        }

        let index = self.index;
        let offset = offset.rem_euclid(len) as usize;

        Some((index + offset) % self.files.len())
    }
}
