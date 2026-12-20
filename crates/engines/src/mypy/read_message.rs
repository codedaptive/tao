use super::Message;

pub(crate) fn read_message(line: &str) -> serde_json::Result<Message> {
    serde_json::from_str(line)
}
