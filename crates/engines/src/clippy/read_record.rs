use super::Record;

pub(crate) fn read_record(line: &str) -> Option<Record> {
    let mut record: Record = serde_json::from_str(line).ok()?;
    if record.reason != "compiler-message" {
        record.message = None;
    }
    Some(record)
}
