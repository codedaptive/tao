use super::{actionlint_refusal, parse_actionlint, run_actionlint, unknown_kind};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

const TEMPLATE: &str = r#"{"kinds":{{json allKinds}},"errors":{{json .}}}"#;

pub static ACTIONLINT: Entry = Entry {
    name: "actionlint",
    engine: Engine::Actionlint,
    program: "actionlint",
    needs: &["actionlint"],
    never: None,
    args: &["-no-color", "-format", TEMPLATE],
    pick: Pick::None,
    params: Params::Args(&[]),
    config: None,
    after: &[],
    narrow: Narrow::Flow,
    version: Some(VersionProbe { args: &["-version"], read: version_word, wrap: None }),
    lines: &["1.7"],
    since: &[],
    refuse: actionlint_refusal,
    unknown: unknown_kind,
    read: parse_actionlint,
    run: run_actionlint,
};
