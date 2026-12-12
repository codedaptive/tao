use super::{stripped_text, ProjectSettings, StrippedCopy};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

impl StrippedCopy {
    pub(crate) fn write(
        settings: &ProjectSettings,
        read: &dyn Fn(&Path) -> io::Result<String>,
    ) -> io::Result<StrippedCopy> {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("cctao-ruff-settings-{}-{n}", std::process::id()));
        std::fs::create_dir(&folder)?;
        let mut copy = StrippedCopy { path: folder.join("0-ruff.toml"), folder, files: Vec::new() };
        for (i, file) in settings.chain.iter().enumerate().rev() {
            let text = read(file).map_err(|err| {
                io::Error::new(err.kind(), format!("cannot read the ruff settings {}: {err}", file.display()))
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
