use crate::vips_formats;
use std::{
    fs,
    fs::read_dir,
    path::{Path, PathBuf},
};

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

        instance.rescan()?;

        if path.is_file()
            && let Ok(target) = fs::canonicalize(path)
        {
            instance.index = instance
                .files
                .iter()
                .position(|f| fs::canonicalize(f).is_ok_and(|p| p == target))
                .unwrap_or(instance.index);
        }

        Ok(instance)
    }

    pub fn rescan(&mut self) -> Result<(), GalleryError> {
        let current = self.current().map(Path::to_path_buf);

        let files = match read_dir(&self.directory) {
            Ok(entries) => entries
                .filter_map(|r| r.ok())
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .filter(|p| vips_formats::supports(p))
                .collect(),
            Err(error) => {
                self.files.clear();
                self.index = 0;
                return Err(error.into());
            }
        };

        self.files = files;
        self.files.sort_unstable();
        self.restore_index(current);

        Ok(())
    }

    pub fn update(&mut self, paths: &[&Path]) {
        let current = self.current().map(Path::to_path_buf);
        for path in paths {
            let Some(path) = self.normalize_path(path) else {
                continue;
            };
            let is_gallery_image = path.is_file() && vips_formats::supports(&path);
            match self.files.binary_search(&path) {
                Ok(i) if !is_gallery_image => {
                    self.files.remove(i);
                }
                Err(i) if is_gallery_image => {
                    self.files.insert(i, path);
                }
                _ => {}
            }
        }
        self.restore_index(current);
    }

    pub fn select_by_path(&mut self, path: &Path) {
        if let Some(path) = self.normalize_path(path) {
            self.index = self
                .files
                .iter()
                .position(|f| f == &path)
                .unwrap_or(self.index);
        }
    }

    fn normalize_path(&self, path: &Path) -> Option<PathBuf> {
        if path == self.directory {
            return None;
        }
        let file_name = path.file_name()?;
        Some(self.directory.join(file_name))
    }

    fn restore_index(&mut self, current: Option<PathBuf>) {
        self.index = match current {
            Some(path) => self
                .files
                .iter()
                .position(|f| f == &path)
                .unwrap_or_else(|| self.index.min(self.files.len().saturating_sub(1))),
            None => 0,
        };
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn navigate(&mut self, offset: isize) {
        if let Some(index) = self.index_at_offset(offset) {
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
        let offset = usize::try_from(offset.rem_euclid(len)).ok()?;

        Some((index + offset) % self.files.len())
    }
}
