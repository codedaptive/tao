//! `tao_silencers`: the silencers Tao's own ruff rules set.

use super::{Silencer, SilencerSource};
use rules::{Engine, Rule};

/// Tao's silencers from the ruff rules among `rules` (other engines' rules are left out), read through
/// `Rule::ruff_ignore` and `Rule::ruff_per_file_ignores`. First one `ignore` entry per selector, in rule order then
/// item order, each selector once; then one `per_file_ignores` entry per distinct glob, in order of first appearance,
/// holding that glob's selectors from every rule that names it, in order, each once. A selector two rules both
/// silence is one entry, so it is counted once.
pub(crate) fn tao_silencers(rules: &[Rule]) -> Vec<Silencer> {
    let ruff: Vec<&Rule> = rules.iter().filter(|rule| rule.engine == Engine::Ruff).collect();
    let mut ignored: Vec<String> = Vec::new();
    let mut globs: Vec<(String, Vec<String>)> = Vec::new();
    for rule in &ruff {
        push_new(&mut ignored, rule.ruff_ignore());
    }
    for rule in &ruff {
        for (glob, selectors) in rule.ruff_per_file_ignores() {
            let at = globs.iter().position(|(seen, _)| *seen == glob).unwrap_or_else(|| {
                globs.push((glob, Vec::new()));
                globs.len() - 1
            });
            push_new(&mut globs[at].1, selectors);
        }
    }
    let ignore = ignored.into_iter().map(|selector| tao(None, "ignore", vec![selector]));
    ignore.chain(globs.into_iter().map(|(glob, selectors)| tao(Some(glob), "per_file_ignores", selectors))).collect()
}

/// Appends each of `selectors` that `held` does not hold yet, in order.
fn push_new(held: &mut Vec<String>, selectors: Vec<String>) {
    for selector in selectors {
        if !held.contains(&selector) {
            held.push(selector);
        }
    }
}

fn tao(glob: Option<String>, setting: &str, selectors: Vec<String>) -> Silencer {
    Silencer { source: SilencerSource::Tao, file: None, setting: setting.to_string(), glob, selectors }
}
