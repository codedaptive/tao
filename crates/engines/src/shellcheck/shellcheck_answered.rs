use super::is_parse_failure;
use crate::answered_chars::answered_chars;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Report<'a> {
    #[serde(borrow)]
    comments: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Comment {
    code: u32,
    #[serde(default)]
    level: String,
}

pub(crate) fn shellcheck_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Report>(stdout) else {
        return 0;
    };
    answered_chars(output.comments.into_iter().map(|raw| {
        let answered = serde_json::from_str::<Comment>(raw.get()).ok().map(|item| {
            (!checks.is_empty() && is_parse_failure(&item.level, item.code))
                || checks.contains(&format!("SC{}", item.code).as_str())
        });
        (raw.get(), answered)
    }))
}
