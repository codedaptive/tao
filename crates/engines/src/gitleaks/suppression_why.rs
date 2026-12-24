use super::{extend_chain, ignore_listed, GITLEAKS_IGNORE};
use crate::regular_text::regular_text;
use std::path::Path;

const FILES: usize = 3;

const EXCEPTION: &str = "the rule file is the only home for an exception, so cctao reads no findings under it";

pub(crate) fn suppression_why(folder: &Path, config: Option<&str>, files: &dyn ports::Files) -> Option<String> {
    if let Some(why) = extend_chain(folder, config, &|path| regular_text(path, files)).take(FILES).find_map(|(_, why)| why) {
        return Some(why);
    }
    regular_text(&folder.join(GITLEAKS_IGNORE), files)
        .filter(|text| ignore_listed(text))
        .map(|_| format!("`.gitleaksignore` in the rule's folder lists findings to ignore; {EXCEPTION}"))
}
