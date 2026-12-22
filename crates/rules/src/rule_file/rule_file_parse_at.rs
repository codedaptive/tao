use super::RuleFile;
use crate::Problem;
use std::path::Path;

impl RuleFile {
    pub fn parse_at(path: &Path, text: &str) -> Result<RuleFile, Vec<Problem>> {
        RuleFile::parse(text, RuleFile::folder_of(path))
    }
}
