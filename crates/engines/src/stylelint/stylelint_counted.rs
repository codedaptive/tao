use super::report_line;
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

pub(crate) fn stylelint_counted(stderr: &str, checks: &[&str]) -> usize {
    let total = stderr.chars().count();
    let Some(report) = report_line(stderr) else {
        return total;
    };
    let outside = total - report.chars().count();
    let Ok(files) = serde_json::from_str::<Vec<File>>(report) else {
        return outside;
    };
    let mut count = outside;
    for raw in files.into_iter().flat_map(|file| file.warnings) {
        let Ok(record) = serde_json::from_str::<Record>(raw.get()) else {
            return outside;
        };
        if record.id.is_some_and(|id| checks.contains(&id.as_str())) {
            count += raw.get().chars().count();
        }
    }
    count
}
