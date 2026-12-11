//! `Drop for Home`: removes the test's folder and everything in it.

use super::home::Home;
use std::fs;

impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}
