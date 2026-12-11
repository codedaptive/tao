//! A test-owned temporary folder removed on drop.

use std::path::PathBuf;

pub(super) struct Home(pub(super) PathBuf);
