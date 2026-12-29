//! `NO_ADAPTER`: the why every `Engine::Tessera` rule is not available, built from `Engine::Tessera.name()`.

use rules::Engine;

const PREFIX: &str = "no adapter for ";
const NAME: &str = Engine::Tessera.name();
const SUFFIX: &str = " in this build";
const LEN: usize = PREFIX.len() + NAME.len() + SUFFIX.len();
const BYTES: [u8; LEN] = joined();

/// The why for every `Engine::Tessera` rule: `no adapter for <name> in this build`, with `Engine::Tessera.name()`.
/// Built at compile time because `Entry::never` is a `&'static str` and the text must follow `name()`.
pub(super) const NO_ADAPTER: &str = match core::str::from_utf8(&BYTES) {
    Ok(text) => text,
    Err(_) => panic!("NO_ADAPTER is not UTF-8"),
};

/// `PREFIX`, `NAME` and `SUFFIX`, one after the other.
const fn joined() -> [u8; LEN] {
    let mut out = [0u8; LEN];
    let parts = [PREFIX.as_bytes(), NAME.as_bytes(), SUFFIX.as_bytes()];
    let mut at = 0;
    let mut part = 0;
    while part < parts.len() {
        let mut i = 0;
        while i < parts[part].len() {
            out[at] = parts[part][i];
            at += 1;
            i += 1;
        }
        part += 1;
    }
    out
}
