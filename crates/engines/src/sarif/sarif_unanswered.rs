use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Log<'a> {
    #[serde(borrow)]
    runs: Vec<Run<'a>>,
}

#[derive(Deserialize)]
struct Run<'a> {
    #[serde(default, borrow)]
    results: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct ResultRule {
    #[serde(rename = "ruleId")]
    rule_id: Option<String>,
    rule: Option<Reference>,
}

#[derive(Deserialize)]
struct Reference {
    id: Option<String>,
}

pub(crate) fn sarif_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(log) = serde_json::from_str::<Log>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in log.runs.into_iter().flat_map(|run| run.results) {
        let Ok(result) = serde_json::from_str::<ResultRule>(raw.get()) else {
            return 0;
        };
        let id = result.rule_id.or_else(|| result.rule?.id);
        if !id.is_some_and(|id| checks.iter().any(|check| *check == "ALL" || check.split(',').any(|part| part == id))) {
            count += raw.get().chars().count();
        }
    }
    count
}
