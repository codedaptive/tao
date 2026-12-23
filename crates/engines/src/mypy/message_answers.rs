use super::Message;

impl Message {
    pub(crate) fn answers(&self, checks: &[&str]) -> bool {
        self.severity == "error" && self.code.as_deref().is_some_and(|code| checks.contains(&code))
    }
}
