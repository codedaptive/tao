// codechi:test zut
use super::{run_git_with, GIT};
use crate::change_of::change_of;
use crate::host::Host;
use crate::types::Stop;
use rules::{Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-git-folder";

fn rule(check: &str, params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"{check}\"\nfix = \"f\"\npaths = [\"src/**\", \"tests/**\"]\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

#[test]
fn a_param_the_flow_cannot_read_fails_before_the_change_is_read() {
    let cases = [
        ("test_ratio", "max_ratio = 0, floor = 40, test_paths = [\"t/**\"]", "git param max_ratio: must be a number from 0.1 to 100"),
        ("test_ratio", "max_ratio = 1.5, floor = 100001, test_paths = [\"t/**\"]", "git param floor: must be a whole number from 0 to 100000"),
        ("test_ratio", "max_ratio = 1.5, floor = 40, test_paths = []", "git param test_paths: must be a list of glob strings"),
        ("test_ratio", "max_ratio = 1.5, test_paths = [\"t/**\"]", "git param floor: a git rule needs it"),
    ];
    for (check, params, want) in cases {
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
        let got = run_git_with(&|dir, base, keep| change_of(dir, base, keep, host.ports), &GIT, &rule(check, params), Path::new(FOLDER), &host);
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: want.to_string() }), "{check} {params}");
        assert_eq!(host.raw_chars.get(), None, "{check} {params}");
    }
}
