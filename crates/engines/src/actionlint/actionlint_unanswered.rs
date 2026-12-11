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

pub(crate) fn actionlint_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(output) = serde_json::from_str::<Report>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in output.errors {
        let Ok(item) = serde_json::from_str::<Error>(raw.get()) else {
            return 0;
        };
        if !checks.contains(&item.kind.as_str()) {
            count += raw.get().chars().count();
        }
    }
    count
}
