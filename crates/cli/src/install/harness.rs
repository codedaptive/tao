//! `Harness`: an AI coding harness `cctao install` can wire its skill into (S-32).

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Harness {
    Claude,
    Codex,
    Grok,
}
