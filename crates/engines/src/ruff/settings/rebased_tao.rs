use super::{rebased_silencer, Silencer};
use std::path::Path;

pub(crate) fn rebased_tao(tao: &[Silencer], folder: &Path, cwd: &Path) -> Result<Vec<Silencer>, String> {
    tao.iter().map(|silencer| rebased_silencer(silencer, folder, cwd)).collect()
}
