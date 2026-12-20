use super::ruff_selects;
use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Diagnostic {
    code: Option<String>,
}

pub(crate) fn ruff_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    answered_chars(output.into_iter().map(|raw| {
        (
            raw.get(),
            serde_json::from_str::<Diagnostic>(raw.get()).ok().map(|item| {
                item.code.is_some_and(|code| checks.iter().any(|check| ruff_selects(check, &code)))
            }),
        )
    }))
}
