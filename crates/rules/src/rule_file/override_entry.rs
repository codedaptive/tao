use crate::Severity;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OverrideEntry {
    pub rule: String,
    pub at: usize,
    pub severity: Option<Severity>,
    pub off: bool,
    pub paths: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    pub params: Option<toml::Table>,
    pub library: Option<String>,
    pub sample: Option<String>,
}
