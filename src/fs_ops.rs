use rustix::fs::{CWD, RenameFlags, renameat_with};
use std::borrow::Cow;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum FsOpsError {
    #[error("not a file")]
    NotAFile,

    #[error("{}", fmt_errno(.0))]
    Errno(#[from] rustix::io::Errno),
}

pub fn parse_filename(path: &Path) -> Result<Cow<'_, str>, FsOpsError> {
    path.file_name()
        .ok_or(FsOpsError::NotAFile)
        .map(|file| file.to_string_lossy())
}

pub fn is_valid_filename(name: &str) -> bool {
    Path::new(name).file_name().is_some_and(|file| file == name)
}

pub fn rename_noreplace(old_path: &Path, new_path: &Path) -> Result<(), FsOpsError> {
    if old_path == new_path {
        return Ok(());
    }

    Ok(renameat_with(
        CWD,
        old_path,
        CWD,
        new_path,
        RenameFlags::NOREPLACE,
    )?)
}

fn fmt_errno(err: &rustix::io::Errno) -> String {
    let msg = std::io::Error::from(*err).to_string();
    match msg.split_once(" (os error") {
        Some((plain, _)) => plain.to_owned(),
        None => msg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn is_valid_filename_rejects_paths() {
        let cases = [
            ("foo.png", true),
            ("../x", false),
            ("", false),
            ("a/b.png", false),
        ];

        for (name, expected) in cases {
            assert_eq!(is_valid_filename(name), expected, "{name:?}");
        }
    }

    #[test]
    fn parse_filename_uses_last_component() {
        assert_eq!(parse_filename(Path::new("foo.png")).unwrap(), "foo.png");
        assert_eq!(
            parse_filename(Path::new("/tmp/foo.png")).unwrap(),
            "foo.png"
        );
        assert!(parse_filename(Path::new("/")).is_err());
    }
}
