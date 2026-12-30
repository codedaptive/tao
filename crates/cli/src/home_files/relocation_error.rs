use crate::UsageError;
use ccutillib::config_file::Error;
use std::path::Path;

pub(super) const CHECK_ACCESS: &str = "Check access to the config files and their folders, then run cctao config relocate again.";

pub(super) fn relocation_error(source: &Path, target: &Path, error: &Error) -> UsageError {
    let (source, target) = (source.display(), target.display());
    match error {
        Error::Conflict => UsageError {
            what: format!("cannot relocate {source}: destination {target} is occupied"),
            fix: "Compare the two paths and resolve the conflict by hand.".to_string(),
        },
        Error::SourceRetained(why) => UsageError {
            what: format!("{target} is active; {source} remains: {why}"),
            fix: "Compare both files before removing the legacy file by hand.".to_string(),
        },
        _ => UsageError {
            what: format!("cannot relocate {source} to {target}: {error}"),
            fix: CHECK_ACCESS.to_string(),
        },
    }
}
