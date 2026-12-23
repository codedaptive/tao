// codechi:test zut
use super::{change_adds_of, run_change_adds_with, GIT};
use crate::host::Host;
use crate::types::Stop;
use rules::{Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-git-folder";

fn rule(params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"change_adds\"\nfix = \"f\"\npaths = [\"docs/**\"]\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

#[test]
fn bad_params_fail_before_the_base_is_required_or_the_change_is_read() {
    enum Expected {
        Exact(&'static str),
        Prefix(&'static str),
    }
    for (name, params, base, expected) in [
        (
            "adds missing, before the base is required",
            r#"changed = ["**/*.md"]"#,
            None,
            Expected::Exact("git param adds: a git rule needs it"),
        ),
        (
            "a pattern that does not build",
            r#"changed = ["**/*.md"], adds = ["("]"#,
            Some("abc123"),
            Expected::Prefix("git param adds: bad pattern: "),
        ),
    ] {
        let raw_chars = Cell::new(None);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|_| unreachable!("{name}"),
            on_path: &|_| true,
            raw_chars: &raw_chars,
            skipped: &Default::default(),
            base,
            only: &[],
        };
        let got = run_change_adds_with(&|dir, base, keep| change_adds_of(dir, base, keep, host.ports), &GIT, &rule(params), Path::new(FOLDER), &host);
        assert_eq!(raw_chars.get(), None, "{name}");
        let Err(Stop::Failed { code: None, stderr }) = got else { panic!("{name}: {got:?}") };
        match expected {
            Expected::Exact(text) => assert_eq!(stderr, text, "{name}"),
            Expected::Prefix(prefix) => assert!(stderr.starts_with(prefix), "{name}: {stderr}"),
        }
    }
}
