use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct File<'a> {
    #[serde(borrow)]
    messages: Vec<&'a RawValue>,
    #[serde(default, borrow, rename = "suppressedMessages")]
    suppressed: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Record {
    #[serde(rename = "ruleId")]
    id: Option<String>,
}

pub(crate) fn eslint_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(files) = serde_json::from_str::<Vec<File>>(stdout) else {
        return 0;
    };
    let mut count = 0;
    for raw in files.into_iter().flat_map(|file| file.messages.into_iter().chain(file.suppressed)) {
        let Ok(record) = serde_json::from_str::<Record>(raw.get()) else {
            return 0;
        };
        if !record.id.is_some_and(|id| checks.contains(&id.as_str())) {
            count += raw.get().chars().count();
        }
    }
    count
}
