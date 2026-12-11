//! `Home::new`: a fresh folder under the temp dir, named by process id and a counter so tests never share one.

use super::home::Home;
use std::fs;
use std::io::ErrorKind;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

impl Home {
    pub(super) fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!("cctao-test-home-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create HOME: {e}"),
            }
        }
    }
}
