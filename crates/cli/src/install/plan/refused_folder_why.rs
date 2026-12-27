use crate::look_why::LookWhy;
use rules::HomeSetting;
use std::path::Path;

pub(crate) fn refused_folder_why(folder: &Path, what: LookWhy) -> String {
    let why = format!("{} {what}, not a folder cctao keeps its install record under", folder.display());
    match what {
        LookWhy::SymbolicLink | LookWhy::ReparsePoint => {
            format!("{why} (override: {})", HomeSetting::InstallRecordThroughLinks.name())
        }
        _ => why,
    }
}
