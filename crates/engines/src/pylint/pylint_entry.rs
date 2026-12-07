//! `PYLINT`: the pylint engine as an entry.

use super::{parse_pylint, pylint_refusal, unknown_message};
use crate::entry::{run_plain, version_word, Entry, Narrow, Params, Pick, VersionProbe};
use rules::Engine;

/// `pylint --persistent=n --output-format=json2 --disable=all --enable=unknown-option-value,useless-option-value
/// --enable=<check> [--rcfile=<config>] .` run in the rule file's folder, read by `parse_pylint`. json2 is pylint's
/// current JSON reporter and carries each message's id; the legacy `json` reporter names it `message-id`.
/// `--disable=all` then `--enable=<check>` runs the one message; pylint applies its command line over the rcfile, so
/// a config that disables the check does not hide it. `unknown-option-value` (W0012) and `useless-option-value`
/// (R0022) stay on so pylint says when it does not know the check (`unknown_message`), which makes the rule not
/// available. `--persistent=n` keeps pylint from writing its stats file under the user's home; pylint never
/// reaches the network.
///
/// The check is one pylint message id (`C0121`); anything else, and an old id pylint renamed, is refused before
/// running (`pylint_refusal`), since its findings would carry other ids and read clean. Pylint takes no params: any
/// param makes the rule `Failed` before running. Pylint rules never share a run: `shares_with` has no arm for it.
///
/// Narrowed (`Narrow::Paths`): with paths given, they replace the trailing `.`, each as `./<path>`
/// (pylint does not honour `--`); pylint applies its own `ignore`, `ignore-paths` and `ignore-patterns` to a file it is
/// named, so no flag is needed (run on pylint 4.1.4: each of the three, set to match `skip/b.py` holding an unused import, made `pylint --enable=W0611 skip/b.py` print nothing,
/// where `.` printed the finding of an unmatched file). A check that compares modules
/// (`duplicate-code`, `cyclic-import`) runs apart, over the folder (`runs_apart`).
pub static PYLINT: Entry = Entry {
    name: "pylint",
    engine: Engine::Pylint,
    program: "pylint",
    needs: &["pylint"],
    never: None,
    args: &["--persistent=n", "--output-format=json2", "--disable=all", "--enable=unknown-option-value,useless-option-value"],
    pick: Pick::Arg("--enable="),
    params: Params::Args(&[]),
    config: Some("--rcfile="),
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &[] },
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["4.1"],
    refuse: pylint_refusal,
    unknown: unknown_message,
    read: parse_pylint,
    run: run_plain,
};
