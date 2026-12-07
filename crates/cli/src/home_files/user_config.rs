//! `UserConfig`: the keys of `~/.config/cctao/config.toml`.

/// The user's config: `savings_line` gates the text tokens-saved line, `state` whether `cctao check` records under
/// the state folder. Both default to true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UserConfig {
    pub savings_line: bool,
    pub state: bool,
}

impl Default for UserConfig {
    fn default() -> Self {
        UserConfig { savings_line: true, state: true }
    }
}
