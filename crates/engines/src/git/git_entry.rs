use super::{git_params, git_refusal, run_git};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use crate::types::ParseError;
use rules::Engine;

pub static GIT: Entry = Entry {
    name: "git",
    engine: Engine::Git,
    program: "git",
    needs: &["git"],
    never: None,
    args: &[],
    pick: Pick::None,
    params: Params::Flow { check: git_params },
    config: None,
    after: &[],
    narrow: Narrow::Cannot,
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["2.56"],
    since: &[],
    refuse: git_refusal,
    unknown: |_, _| None,
    read: |_, _, _, _| Err(ParseError { why: "git output is never read: the git entry's flow reads the change".to_string() }),
    run: run_git,
};
