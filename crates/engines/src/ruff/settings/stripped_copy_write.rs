use super::{stripped_text, ProjectSettings, StrippedCopy};
use ports::Files;
use std::path::{Path, PathBuf};

impl<'a> StrippedCopy<'a> {
    pub(crate) fn write(settings: &ProjectSettings, files: &'a dyn Files) -> Result<Self, String> {
        let folder = files.make_temp_dir("ruff-settings").map_err(|err| err.to_string())?;
        let path = write_chain(&settings.chain, &folder, files).inspect_err(|_| {
            let _ = files.remove_temp_dir(&folder);
        })?;
        Ok(Self { path, folder, files })
    }
}

fn write_chain(chain: &[PathBuf], folder: &Path, files: &dyn Files) -> Result<PathBuf, String> {
    let mut path = None;
    for (i, file) in chain.iter().enumerate().rev() {
        let text = files.read_text(file)
            .map_err(|err| format!("cannot read the ruff settings {}: {err}", file.display()))?;
        let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
        let stripped = stripped_text(&text, pyproject, path.as_deref())
            .map_err(|error| format!("ruff settings {}: {error}", file.display()))?;
        path = Some(files.write_new_file(folder, &format!("{i}-ruff.toml"), stripped.as_bytes(), None)
            .map_err(|err| err.to_string())?);
    }
    path.ok_or_else(|| "the ruff settings chain is empty".into())
}
