use super::Scope;
use crate::{Engine, Kind, RuleCases, Severity};

#[derive(Debug, Clone)]
pub struct Rule {
    pub id: String,
    pub engine: Engine,
    pub kind: Kind,
    pub check: String,
    pub config: Option<String>,
    pub paths: Vec<String>,
    pub exclude: Vec<String>,
    pub kits: Vec<String>,
    pub outside_kits: Vec<String>,
    pub severity: Severity,
    pub fix: String,
    pub params: toml::Table,
    pub scope: Scope,
    pub enforces: Option<String>,
    pub leaves: Option<String>,
    pub only_with_base: bool,
    pub required_params: Vec<String>,
    pub not_applicable: Option<String>,
    pub embedded_text: Option<&'static str>,
    pub embedded_cases: Option<RuleCases>,
    pub failing_params: toml::Table,
    pub passing_params: toml::Table,
    pub position: usize,
    pub library: Option<String>,
    pub sample: Option<String>,
}
