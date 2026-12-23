use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Report<'a> {
    #[serde(borrow)]
    vulnerabilities: Vulnerabilities<'a>,
    #[serde(borrow)]
    warnings: BTreeMap<String, Vec<&'a RawValue>>,
}

#[derive(Deserialize)]
struct Vulnerabilities<'a> {
    #[serde(borrow)]
    list: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Found {
    advisory: Option<Advisory>,
}

#[derive(Deserialize)]
struct Advisory {
    id: String,
}

pub(crate) fn cargo_audit_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(report) = serde_json::from_str::<Report>(stdout) else {
        return 0;
    };
    let vulnerabilities = ("vulnerability", &report.vulnerabilities.list);
    let warnings = report.warnings.iter().map(|(kind, list)| (kind.as_str(), list));
    let records = std::iter::once(vulnerabilities)
        .chain(warnings)
        .flat_map(|(kind, list)| list.iter().map(move |raw| (kind, raw)));
    answered_chars(records.map(|(kind, raw)| {
        let answered = serde_json::from_str::<Found>(raw.get()).ok().map(|found| {
            found.advisory.is_some_and(|a| {
                checks.contains(&"all") || checks.contains(&kind) || checks.contains(&a.id.as_str())
            })
        });
        (raw.get(), answered)
    }))
}
