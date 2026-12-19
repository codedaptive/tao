use super::RuleFile;
use crate::{Date, Exception};

impl RuleFile {
    pub fn split_exceptions(&self, day: Date) -> (Vec<&Exception>, Vec<(&Exception, Date)>) {
        let mut in_force = Vec::new();
        let mut expired = Vec::new();
        for exception in &self.exceptions {
            match exception.expires {
                Some(date) if !exception.holds_on(day) => expired.push((exception, date)),
                _ => in_force.push(exception),
            }
        }
        (in_force, expired)
    }
}
