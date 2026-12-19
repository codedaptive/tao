use std::path::PathBuf;

#[derive(Debug)]
pub enum ReportError {
    Vcs(ports::RepoError),
    Folder { folder: PathBuf, why: String },
}
