use crate::refusal_overrides::RefusalOverrides;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UserConfig {
    pub savings_line: Option<bool>,
    pub state: bool,
    pub overrides: RefusalOverrides,
    pub overrides_table: bool,
    pub override_problems: Vec<String>,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            savings_line: None,
            state: true,
            overrides: RefusalOverrides::default(),
            overrides_table: false,
            override_problems: Vec::new(),
        }
    }
}
