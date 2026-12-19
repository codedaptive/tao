// codechi:test zut
use super::{line_refs_of, run_line_refs_with, GIT};
use crate::change_of::change_of;
use crate::host::Host;
use crate::types::Stop;
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn run_line_refs_with_checks_params_and_base_before_reading() {
    let folder = Path::new("/no/such/engines-zut-git-folder");
    let cases = [
        (
            "params before base", "extensions = [\"\"]",
            Err(Stop::Failed { code: None, stderr: "git param extensions: an extension is empty".into() }),
        ),
        (
            "base required before reading", "extensions = [\"rs\"]",
            Err(Stop::NotAvailable { why: "reports only what a change adds; run with --base".into() }),
        ),
    ];
    for (name, params, want) in cases {
        let text = format!(
            "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"line_refs\"\nfix = \"f\"\npaths = [\"docs/**\"]\nonly_with_base = true\nparams = {{ {params} }}\n"
        );
        let rule = RuleFile::parse(&text, folder).unwrap().rules.remove(0);
        let host = Host {
            run: &|_| unreachable!("{name}"), on_path: &|_| unreachable!("{name}"), raw_chars: &Cell::new(None),
            skipped: &Default::default(), base: None, only: &[],
        };
        assert_eq!(run_line_refs_with(&line_refs_of, &change_of, &GIT, &rule, folder, &host), want, "{name}");
        assert_eq!(host.raw_chars.get(), None, "{name}");
    }
}
