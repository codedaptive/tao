// codechi:test zut
use super::{co_change_of, run_co_change_with, GIT};
use crate::host::Host;
use crate::types::Stop;
use rules::{Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-git-folder";

fn rule(params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"co_change\"\nfix = \"f\"\npaths = [\"src/**\", \"docs/**\"]\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

#[test]
fn a_param_the_flow_cannot_read_fails_before_the_change_is_read() {
    let cases = [
        ("with = [\"docs/INTERFACE.md\"]", "git param changed: a git rule needs it"),
        ("changed = [\"**/*.rs\"], with = []", "git param with: must be a list of glob strings"),
    ];
    for (params, want) in cases {
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|_| unreachable!(),
            on_path: &|_| true,
            raw_chars: &Cell::new(None),
            skipped: &Default::default(),
            uncertain: &Default::default(),
            base: Some("abc123"),
            only: &[],
            settings: &[],
        };
        let got = run_co_change_with(
            &|dir, base, keep| {
                Ok(co_change_of(dir, base, keep, host.ports)?.into_iter().map(|(path, line, _)| (path, line)).collect())
            },
            &GIT, &rule(params), Path::new(FOLDER), &host,
        );
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: want.to_string() }), "{params}");
        assert_eq!(host.raw_chars.get(), None, "{params}");
    }
}
