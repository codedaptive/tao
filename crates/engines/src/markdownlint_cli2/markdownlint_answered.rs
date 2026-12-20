use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct LintError {
    #[serde(rename = "ruleNames")]
    rule_names: Vec<String>,
}

pub(crate) fn markdownlint_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    answered_chars(output.into_iter().map(|raw| {
        (
            raw.get(),
            serde_json::from_str::<LintError>(raw.get()).ok().map(|item| {
                item.rule_names.iter().any(|name| checks.iter().any(|check| name.eq_ignore_ascii_case(check)))
            }),
        )
    }))
}
