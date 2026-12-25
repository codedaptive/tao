use super::Message;

pub(crate) fn error_line(member: &str, message: &Message) -> String {
    let place = message
        .spans
        .iter()
        .find(|span| span.is_primary)
        .map(|span| format!("{}:{}:{}: ", span.file_name, span.line_start, span.column_start))
        .unwrap_or_default();
    let code = message.code.as_ref().map(|code| format!("[{}]", code.code)).unwrap_or_default();
    format!("{member}: {place}error{code}: {}", message.message.lines().next().unwrap_or_default())
}
