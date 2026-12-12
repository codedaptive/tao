use super::is_parse_failure;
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
    let mut count = 0;
    for raw in output.comments {
        let Ok(item) = serde_json::from_str::<Comment>(raw.get()) else {
            return 0;
        };
        if (!checks.is_empty() && is_parse_failure(&item.level, item.code)) || checks.contains(&format!("SC{}", item.code).as_str()) {
            count += raw.get().chars().count();
        }
    }
    count
}
