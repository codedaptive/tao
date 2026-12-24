use super::{config_text, extend_chain, ignore_listed, ignore_text, GITLEAKS_IGNORE};
use std::path::Path;

const EXCEPTION: &str = "the rule file is the only home for an exception, so cctao reads no findings under it";

pub(crate) fn suppression_why(folder: &Path, config: Option<&str>, files: &dyn ports::Files) -> Option<String> {
    if let Some(why) = extend_chain(folder, config, &|path| config_text(path, files)).find_map(|(_, why)| why) {
        return Some(why);
    }
    match ignore_text(&folder.join(GITLEAKS_IGNORE), files) {
        Err(error) => Some(format!(
            "`.gitleaksignore` in the rule's folder cannot be read ({error}), so cctao cannot tell whether it lists findings to ignore and reads no findings under it"
        )),
        Ok(Some(text)) if ignore_listed(&text) => Some(format!(
            "`.gitleaksignore` in the rule's folder lists findings to ignore; {EXCEPTION}"
        )),
        Ok(_) => None,
    }
}
