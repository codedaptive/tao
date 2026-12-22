use super::{Engine, Finding, Kind, RelPath, Severity};

impl Finding {
    pub fn new(
        rule: impl Into<String>,
        (engine, kind, severity): (Engine, Kind, Severity),
        path: RelPath,
        line: impl Into<Option<u32>>,
        col: Option<u32>,
        what: impl Into<String>,
        fix: impl Into<String>,
    ) -> Finding {
        Finding {
            rule: rule.into(),
            engine,
            kind,
            severity,
            owner: None,
            path,
            line: line.into(),
            col,
            what: what.into(),
            fix: fix.into(),
            library: None,
            sample: None,
        }
    }
}
