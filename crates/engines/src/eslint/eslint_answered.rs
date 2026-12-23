use crate::answered_chars::answered_chars;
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

pub(crate) fn eslint_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(files) = serde_json::from_str::<Vec<File>>(stdout) else {
        return 0;
    };
    answered_chars(
        files.into_iter().flat_map(|file| file.messages.into_iter().chain(file.suppressed)).map(|raw| {
            (
                raw.get(),
                serde_json::from_str::<Record>(raw.get()).ok().map(|item| {
                    item.id.is_some_and(|id| checks.contains(&id.as_str()))
                }),
            )
        }),
    )
}
