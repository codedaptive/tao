use crate::{OverrideInForce, Report};

impl Report {
    pub fn with_overrides(mut self, entries: Vec<OverrideInForce>) -> Report {
        self.overrides_in_force = entries;
        self.overrides_in_force.sort_by(|a, b| (&a.setting, &a.file).cmp(&(&b.setting, &b.file)));
        self
    }
}
