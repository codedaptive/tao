//! `StrippedCopy::write`: writes the stripped copy of a project's settings chain into a new temporary folder.

use super::{stripped_text, ProjectSettings, StrippedCopy};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Numbers the folders this process makes, so two copies made at once never share a folder.
static NEXT: AtomicU64 = AtomicU64::new(0);

impl StrippedCopy {
    /// A new folder `cctao-ruff-settings-<pid>-<n>` under `std::env::temp_dir()` holding `<i>-ruff.toml` for each
    /// file `i` of `settings.chain`: its text as `read` gives it, through `stripped_text`. They are written from the
    /// last to the first so each copy's `extend` can name the next one's copy by its absolute path (proof e3, e4).
    /// The folder and the files are created new, never over existing ones. A file `read` gives no text for is a
    /// `NotFound` error and one whose settings do not parse is `InvalidData`, each naming the file; on any error the
    /// value is dropped, so what was made is removed again.
    pub(crate) fn write(settings: &ProjectSettings, read: &dyn Fn(&Path) -> Option<String>) -> io::Result<StrippedCopy> {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("cctao-ruff-settings-{}-{n}", std::process::id()));
        std::fs::create_dir(&folder)?;
        let mut copy = StrippedCopy { path: folder.join("0-ruff.toml"), folder, files: Vec::new() };
        for (i, file) in settings.chain.iter().enumerate().rev() {
            let text = read(file).ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, format!("cannot read ruff settings {}", file.display()))
            })?;
            let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
            let next = copy.folder.join(format!("{}-ruff.toml", i + 1));
            let extend = (i + 1 < settings.chain.len()).then_some(next.as_path());
            let stripped = stripped_text(&text, pyproject, extend).map_err(|error| {
                io::Error::new(io::ErrorKind::InvalidData, format!("ruff settings {}: {error}", file.display()))
            })?;
            let path = copy.folder.join(format!("{i}-ruff.toml"));
            let mut out = OpenOptions::new().write(true).create_new(true).open(&path)?;
            copy.files.push(path);
            out.write_all(stripped.as_bytes())?;
        }
        Ok(copy)
    }
}
