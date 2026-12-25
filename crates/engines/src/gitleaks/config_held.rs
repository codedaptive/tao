use crate::config_missing::config_missing;
use ports::Files;
use std::path::Path;

pub(crate) fn config_held(dir: &Path, files: &dyn Files) -> bool {
    !files.read_info(&dir.join(super::GITLEAKS_CONFIG)).is_err_and(|error| config_missing(&error))
}
