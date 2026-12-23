use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Report<'a> {
    #[serde(borrow)]
    errors: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Error {
    kind: String,
}

pub(crate) fn actionlint_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Report>(stdout) else {
        return 0;
    };
    answered_chars(output.errors.into_iter().map(|raw| {
        let answered = serde_json::from_str::<Error>(raw.get()).ok().map(|item| checks.contains(&item.kind.as_str()));
        (raw.get(), answered)
    }))
}
