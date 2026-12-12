//! `Harness::folder`: where a harness keeps its user files.

use super::Harness;

impl Harness {
    pub fn folder(self) -> &'static str {
        match self {
            Harness::Claude => ".claude",
            Harness::Codex => ".codex",
            Harness::Grok => ".grok",
        }
    }
}
