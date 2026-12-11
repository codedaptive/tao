//! `UserConfig`: the keys of `~/.config/cctao/config.toml`.

/// The user's config: `savings_line` is the config's step of the tokens-saved line's switch (`savings_line_on`), None
/// when the file does not set it; `state` is whether `cctao check` records under the state folder, true by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UserConfig {
    pub savings_line: Option<bool>,
    pub state: bool,
}

impl Default for UserConfig {
    fn default() -> Self {
        UserConfig { savings_line: None, state: true }
    }
}
