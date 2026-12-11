use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct LintError {
    #[serde(rename = "ruleNames")]
    rule_names: Vec<String>,
}

pub(crate) fn markdownlint_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in output {
        let Ok(item) = serde_json::from_str::<LintError>(raw.get()) else {
            return 0;
        };
        if !item.rule_names.iter().any(|name| checks.iter().any(|check| name.eq_ignore_ascii_case(check))) {
            count += raw.get().chars().count();
        }
    }
    count
}
