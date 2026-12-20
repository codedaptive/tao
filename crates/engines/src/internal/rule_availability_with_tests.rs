// codechi:test zut
use crate::availability_with::availability_with;
use crate::engine_hits_with::engine_hits_with;
use crate::engine_version::engine_version;
use crate::engine_versions::engine_versions;
use crate::host::Host;
use crate::rule_availability_with::rule_availability_with;
use crate::types::{Availability, Stop};
use procio::{Cmd, Output};
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn a_missing_program_prevents_the_rule_version_probe() {
    let rule = rules::Rule::new("r", rules::Engine::Ruff, "E711");
    let host = Host {
        run: &|_| panic!("unexpected run"), on_path: &|_| false, raw_chars: &Cell::new(None),
        skipped: &Default::default(), base: None, only: &[],
    };
    let got = rule_availability_with(&rule, Path::new("."), &host, |_, _, _| panic!("unexpected probe"));
    assert_eq!(got, Availability::NotAvailable { why: "ruff not found on PATH".into() });
}

#[test]
fn rule_availability_and_check_agree() {
    let folder = Path::new("/no/such/engines-zut-folder");
    for (engine, check, config, banner, why) in [
        ("shellcheck", "SC2086", "", "version: 0.6.0",
            Some("shellcheck 0.6.0 lacks -f json1, which cctao uses for this rule; install shellcheck 0.7.0 or later")),
        ("shellcheck", "SC2286", "", "version: 0.7.2",
            Some("shellcheck 0.7.2 lacks SC2286, which cctao uses for this rule; install shellcheck 0.8.0 or later")),
        ("shellcheck", "SC2086", "config = 'x.rc'", "version: 0.9.0",
            Some("shellcheck 0.9.0 lacks --rcfile, which cctao uses for this rule; install shellcheck 0.10.0 or later")),
        ("markdownlint", "descriptive-link-text", "", "markdownlint-cli2 v0.17.0",
            Some("markdownlint 0.17.0 lacks MD059, which cctao uses for this rule; install markdownlint 0.18.0 or later")),
        ("shellcheck", "SC2086", "", "version: 0.8.0", None),
    ] {
        let text = format!("version = 1\n[[rule]]\nid = 'r'\nengine = '{engine}'\ncheck = '{check}'\nfix = 'f'\n{config}\n");
        let file = RuleFile::parse(&text, folder).unwrap();
        let rule = &file.rules[0];
        let run = |cmd: &Cmd| {
            let stdout = if cmd.args.iter().any(|arg| arg == "--version" || arg == "--help") {
                banner
            } else {
                r#"{"comments":[]}"#
            };
            Ok(Output { code: Some(0), stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let versions = engine_versions(&file, Some(folder), &host, engine_version);
        let verdict = rule_availability_with(rule, folder, &host, engine_version);
        let result = engine_hits_with(rule, Ok(folder), &host, &versions, &|_| Ok(vec!["src/a.sh".into()]));
        if let Some(why) = why {
            assert_eq!(verdict, Availability::NotAvailable { why: why.into() }, "{banner} {check}");
            assert_eq!(result, Err(Stop::NotAvailable { why: why.into() }), "{banner} {check}");
        } else {
            assert_eq!(verdict, Availability::Available, "{banner} {check}");
            assert!(!matches!(result, Err(Stop::NotAvailable { .. })), "{banner} {check}: {result:?}");
        }
        if check == "SC2286" || why.is_none() {
            assert_eq!(availability_with(rule.engine, folder, &host, engine_version), Availability::Available, "{banner}");
        }
    }
}
