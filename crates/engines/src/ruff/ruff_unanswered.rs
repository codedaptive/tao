use super::ruff_selects;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Diagnostic {
    code: Option<String>,
}

pub(crate) fn ruff_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in output {
        let Ok(item) = serde_json::from_str::<Diagnostic>(raw.get()) else {
            return 0;
        };
        if !item.code.is_some_and(|code| checks.iter().any(|check| ruff_selects(check, &code))) {
            count += raw.get().chars().count();
        }
    }
    count
}
