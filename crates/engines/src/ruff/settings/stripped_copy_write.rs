use super::{stripped_text, ProjectSettings, StrippedCopy};
use ports::Files;
use std::path::PathBuf;

impl<'a> StrippedCopy<'a> {
    pub(crate) fn write(settings: &ProjectSettings, files: &'a dyn Files) -> Result<Self, String> {
        let folder = files.make_temp_dir("ruff-settings").map_err(|err| err.to_string())?;
        let mut copy = Self { path: PathBuf::new(), folder, files };
        for (i, file) in settings.chain.iter().enumerate().rev() {
            let text = files.read_text(file)
                .map_err(|err| format!("cannot read the ruff settings {}: {err}", file.display()))?;
            let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
            let extend = (i + 1 < settings.chain.len()).then_some(copy.path.as_path());
            let stripped = stripped_text(&text, pyproject, extend)
                .map_err(|error| format!("ruff settings {}: {error}", file.display()))?;
            copy.path = files.write_new_file(&copy.folder, &format!("{i}-ruff.toml"), stripped.as_bytes(), None)
                .map_err(|err| err.to_string())?;
        }
        Ok(copy)
    }
}
