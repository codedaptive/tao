use crate::folder_files::folder_files;
use crate::git_listing::git_listing;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn listed_at(top: &Path, folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    Ok(folder_files(top, folder, &git_listing(top, ports)?, &[]))
}
