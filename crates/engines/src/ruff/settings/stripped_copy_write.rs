use super::{stripped_text, ProjectSettings, StrippedCopy};
use ports::Files;
use std::path::{Path, PathBuf};

impl<'a> StrippedCopy<'a> {
    pub(crate) fn write(
        settings: &ProjectSettings,
        texts: &[(PathBuf, String)],
        files: &'a dyn Files,
    ) -> Result<Self, String> {
        let folder = files.make_temp_dir("ruff-settings").map_err(|err| err.to_string())?;
        let mut copy = Self { path: PathBuf::new(), folder, files };
        copy.path = write_chain(&settings.chain, texts, &copy.folder, files)?;
        Ok(copy)
    }
}

fn write_chain(
    chain: &[PathBuf],
    texts: &[(PathBuf, String)],
    folder: &Path,
    files: &dyn Files,
) -> Result<PathBuf, String> {
    let mut path = None;
    for (i, file) in chain.iter().enumerate().rev() {
        let (_, text) = texts.iter().find(|(read, _)| read == file)
            .ok_or_else(|| format!("the ruff settings {} were not read in this check", file.display()))?;
        let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
        let stripped = stripped_text(text, pyproject, path.as_deref())
            .map_err(|error| format!("ruff settings {}: {error}", file.display()))?;
        path = Some(files.write_new_file(folder, &format!("{i}-ruff.toml"), stripped.as_bytes(), None)
            .map_err(|err| err.to_string())?);
    }
    path.ok_or_else(|| "the ruff settings chain is empty".into())
}
