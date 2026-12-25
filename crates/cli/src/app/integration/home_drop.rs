use super::home::Home;
use crate::app::remove_case::remove_case;

impl Drop for Home {
    fn drop(&mut self) { remove_case(&self.0).unwrap(); }
}
