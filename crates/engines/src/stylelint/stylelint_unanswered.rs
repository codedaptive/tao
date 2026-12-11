use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct File<'a> {
    #[serde(borrow)]
    warnings: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Record {
    #[serde(rename = "rule")]
    id: Option<String>,
}

pub(crate) fn stylelint_unanswered(stdout: &str, checks: &[&str]) -> usize {
    let Some(report) = stdout.lines().rev().map(str::trim).find(|line| line.starts_with('[')) else {
        return 0;
    };
    let Ok(files) = serde_json::from_str::<Vec<File>>(report) else {
        return 0;
    };
    let mut count = 0;
    for raw in files.into_iter().flat_map(|file| file.warnings) {
        let Ok(record) = serde_json::from_str::<Record>(raw.get()) else {
            return 0;
        };
        if !record.id.is_some_and(|id| checks.contains(&id.as_str())) {
            count += raw.get().chars().count();
        }
    }
    count
}
