use std::io;
use std::path::PathBuf;

pub(crate) fn make_folder(files: &dyn ports::Files, repo: &dyn ports::Repo) -> io::Result<PathBuf> {
    let folder = files.make_temp_dir("baseline").map_err(io::Error::other)?;
    if let Err(e) = repo.init(&folder) {
        let _ = files.remove_temp_dir(&folder);
        return Err(io::Error::other(format!("git init: {e}")));
    }
    Ok(folder)
}
