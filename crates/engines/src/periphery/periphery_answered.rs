use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Scanned {
    hints: Vec<String>,
}

pub(crate) fn periphery_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Vec<&RawValue>>(stdout) else {
        return 0;
    };
    answered_chars(output.into_iter().map(|raw| {
        (
            raw.get(),
            serde_json::from_str::<Scanned>(raw.get()).ok().map(|item| {
                checks.contains(&"all") || item.hints.iter().any(|hint| checks.contains(&hint.as_str()))
            }),
        )
    }))
}
