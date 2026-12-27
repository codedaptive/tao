use std::fs;

use super::throwaway::Throwaway;

impl Drop for Throwaway {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
