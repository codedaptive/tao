use std::path::PathBuf;

#[derive(Debug)]
pub enum ReportError {
    Vcs(ccvcslib::VcsError),
    Folder { folder: PathBuf, why: String },
}
