use super::engine_programs_of::engine_programs_of;
use std::path::Path;

pub fn rule_file_programs(text: &str, folder: &Path) -> Result<Vec<String>, Vec<rules::Problem>> {
    rules::RuleFile::parse(text, folder).map(|file| engine_programs_of(&file.engines()))
}
