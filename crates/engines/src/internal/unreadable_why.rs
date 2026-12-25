use ports::FileError;
use std::path::Path;

pub(crate) fn unreadable_why(config: &Path, err: &FileError) -> String {
    format!("{}: cctao cannot read it: {err}; exceptions go in the rule file", config.display())
}
