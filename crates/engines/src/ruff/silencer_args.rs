//! `silencer_args`: the one ruff argument that applies a set of silencers.

use super::{toml_quoted, Silencer};
use std::ffi::OsString;

/// No silencer: no argument. Otherwise exactly one,
/// `--config=lint.extend-per-file-ignores = {<entries>}`, the entries joined by `, `: first `"*" = [..]` with every
/// ignore-type silencer's selector, then the selectors of a per-file silencer whose glob is exactly `*` (one `"*"`
/// key, as TOML refuses a key twice), left out when empty; then one `<glob> = [..]` per other distinct glob in order
/// of first appearance, with its selectors from every silencer that names it. Each list holds a selector once; glob
/// and selectors are written by `toml_quoted`. Which side a silencer is from does not matter: the caller passes the
/// ones that apply.
///
/// Why one per-file override and not `ignore`: on ruff 0.17.4 any later selection re-enables a code an `ignore`
/// turns off, but a per-file entry silences it whatever the selection, and glob `*` matches every file at any depth
/// (proof L1-L11).
pub(crate) fn silencer_args(silencers: &[Silencer]) -> Vec<OsString> {
    if silencers.is_empty() {
        return Vec::new();
    }
    let mut globs: Vec<(&str, Vec<&str>)> = vec![("*", Vec::new())];
    let ignores = silencers.iter().filter(|silencer| silencer.glob.is_none());
    let per_file = silencers.iter().filter_map(|silencer| Some((silencer.glob.as_deref()?, &silencer.selectors)));
    for (glob, selectors) in ignores.map(|silencer| ("*", &silencer.selectors)).chain(per_file) {
        let at = globs.iter().position(|(seen, _)| *seen == glob).unwrap_or_else(|| {
            globs.push((glob, Vec::new()));
            globs.len() - 1
        });
        for selector in selectors {
            if !globs[at].1.contains(&selector.as_str()) {
                globs[at].1.push(selector);
            }
        }
    }
    let entries: Vec<String> = globs
        .into_iter()
        .filter(|(glob, selectors)| *glob != "*" || !selectors.is_empty())
        .map(|(glob, selectors)| {
            let list: Vec<String> = selectors.into_iter().map(toml_quoted).collect();
            format!("{} = [{}]", toml_quoted(glob), list.join(", "))
        })
        .collect();
    vec![OsString::from(format!("--config=lint.extend-per-file-ignores = {{{}}}", entries.join(", ")))]
}
