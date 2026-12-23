use engines::CheckedRules;
use rules::{Problem, RelPath, Rule, RuleFile};
use std::path::{Path, PathBuf};

pub struct BaselineWorld<'a> {
    pub repo: &'a dyn ports::Repo,
    pub files: &'a dyn ports::Files,
    pub report_ports: &'a report::ReportPorts<'a>,
    pub default_sets: &'a [(String, bool)],
    pub rules_of: &'a dyn Fn(&str) -> Result<Vec<Rule>, Vec<Problem>>,
    pub make_folder: &'a dyn Fn() -> std::io::Result<PathBuf>,
    pub write_file: &'a dyn Fn(&Path, &str) -> std::io::Result<()>,
    pub commit_all: &'a dyn Fn(&Path) -> std::io::Result<String>,
    pub remove_folder: &'a dyn Fn(&Path) -> std::io::Result<()>,
    pub run_rules: &'a dyn Fn(&RuleFile, &Path, &[RelPath], Option<&str>) -> CheckedRules,
}
