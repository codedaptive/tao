use super::{hits_ast_grep, parse_ast_grep};
use crate::entry::{version_word, Entry, Narrow, Params, Pick, RuleConfig, Since, Uses, VersionProbe};
use rules::Engine;

pub static AST_GREP: Entry = Entry {
    name: "ast-grep",
    engine: Engine::AstGrep,
    program: "ast-grep",
    needs: &["ast-grep"],
    never: None,
    args: &["scan", "--custom-languages", "ignore", "--no-ignore", "dot"],
    pick: Pick::File("--rule"),
    params: Params::Template,
    config: None,
    rule_config: RuleConfig::Refused,
    after: &["--json=stream"],
    narrow: Narrow::Paths { whole: &[], flags: &[] },
    version: Some(VersionProbe {
        args: &["--custom-languages", "ignore", "--version"],
        read: version_word,
        wrap: None,
    }),
    lines: &["0.51"],
    since: &[
        Since { what: "--json=stream", version: "0.10.0", uses: Uses::Every },
        Since { what: "--rule", version: "0.1.14", uses: Uses::Every },
    ],
    refuse: |_| None,
    rule_alias: crate::entry::no_alias,
    unknown: |_, _| None,
    read: |out, _check, cwd, folder| parse_ast_grep(out, cwd, folder),
    run: hits_ast_grep,
};
