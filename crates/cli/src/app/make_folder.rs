use std::io;
use std::path::PathBuf;

pub(crate) fn make_folder(files: &dyn ports::Files, repo: &dyn ports::Repo) -> io::Result<PathBuf> {
    let holder = files.make_temp_dir("baseline").map_err(io::Error::other)?;
    let case = holder.join("cctao-baseline-case");
    if let Err(e) = files.make_dir(&case) {
        let _ = files.remove_temp_dir(&holder);
        return Err(io::Error::other(e));
    }
    if let Err(e) = repo.init(&case) {
        let _ = files.remove_temp_dir(&holder);
        return Err(io::Error::other(format!("git init: {e}")));
    }
    Ok(case)
}
