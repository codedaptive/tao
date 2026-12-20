use super::{clippy_matches, Record};

impl Record {
    pub(crate) fn answers(&self, checks: &[&str]) -> bool {
        self.message.as_ref().is_some_and(|message| {
            message.code.as_ref().is_some_and(|code| {
                checks.iter().any(|check| clippy_matches(&code.code, &message.level, check))
            })
        })
    }
}
