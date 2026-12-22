use super::{Rule, Scope};
use crate::{Engine, Kind, Severity};
use globset::GlobSet;

impl Rule {
    pub fn new(id: &str, engine: Engine, check: &str) -> Rule {
        Rule {
            id: id.to_string(),
            engine,
            kind: Kind::Quality,
            check: check.to_string(),
            config: None,
            paths: Vec::new(),
            exclude: Vec::new(),
            kits: Vec::new(),
            outside_kits: Vec::new(),
            severity: Severity::Error,
            fix: String::new(),
            params: toml::Table::new(),
            scope: Scope { include: None, exclude: GlobSet::empty(), excludes_all: false, kits: None },
            enforces: None,
            leaves: None,
            only_with_base: false,
            required_params: Vec::new(),
            not_applicable: None,
            embedded_text: None,
            embedded_cases: None,
            failing_params: toml::Table::new(),
            passing_params: toml::Table::new(),
            position: 0,
            library: None,
            sample: None,
        }
    }
}
