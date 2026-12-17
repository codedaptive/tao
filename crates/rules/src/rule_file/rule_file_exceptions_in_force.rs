use super::RuleFile;
use crate::Date;

impl RuleFile {
    pub fn exceptions_in_force(&self, day: Date) -> usize {
        self.exceptions.iter().filter(|e| e.holds_on(day)).count()
    }
}
