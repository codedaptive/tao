use super::VULTURE_KINDS;

pub(crate) fn code_of(what: &str) -> Option<&'static str> {
    VULTURE_KINDS.iter().find(|(_, starts)| starts.iter().any(|start| what.starts_with(start))).map(|(code, _)| *code)
}
