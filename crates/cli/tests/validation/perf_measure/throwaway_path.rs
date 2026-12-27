use std::path::Path;

use super::throwaway::Throwaway;

impl Throwaway {
    pub fn path(&self) -> &Path {
        &self.0
    }
}
