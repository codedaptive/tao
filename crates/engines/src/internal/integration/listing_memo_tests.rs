// codechi:test zit

use crate::host::Host;
use ports::RepoError;
use ports_fakes::RepoCall;
use procio::Output;
use rules::{Engine, RuleFile, RuleOutcome};
use std::cell::Cell;
use std::path::Path;

#[test]
fn one_listing_per_command() {
    let text = "version = 1\n\
[[rule]]\nid = 'lone'\nengine = 'ast-grep'\ncheck = 'other.yml'\nfix = 'f'\n\
[[rule]]\nid = 'shared-a'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n\
[[rule]]\nid = 'shared-b'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n\
[[rule]]\nid = 'yaml'\nengine = 'yamllint'\ncheck = 'truthy'\nfix = 'f'\n\
[[rule]]\nid = 'shell'\nengine = 'shellcheck'\ncheck = 'SC2086'\nfix = 'f'\n";
    let mut failed = Vec::new();
    for (label, listing_fails, untracked, ast_only) in [
        ("multi-rule run", false, 1, false),
        ("failed listing", true, 0, false),
        ("ast group only", false, 1, true),
    ] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let folder = Path::new(crate::fake_top::FAKE_TOP);
            let repo = crate::fake_copy::fake_copy(&["src/a.js", "src/a.yml", "bin/run.sh"]);
            let repo = if listing_fails {
                repo.with_failure(RepoCall::TrackedEntries, RepoError::Failed {
                    message: "bad index".into(), exit_status: Some(128),
                })
            } else {
                repo
            };
            let files = ports_fakes::FakeFiles::new()
                .with_file(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nrule:\n  pattern: foo()\n")
                .with_file(folder.join("other.yml"), "id: other\nlanguage: JavaScript\nrule:\n  pattern: foo()\n")
                .with_file(folder.join("src/a.js"), "foo();\n")
                .with_file(folder.join("src/a.yml"), "key: value\n")
                .with_file(folder.join("bin/run.sh"), "#!/bin/sh\necho $1\n");
            let mut file = RuleFile::parse(text, folder).unwrap();
            if ast_only {
                file.rules.retain(|rule| rule.engine == Engine::AstGrep);
            }
            let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
            let host = Host {
                ports, run: &|cmd| {
                    let stdout = if cmd.program == "shellcheck" {
                        if cmd.args.iter().any(|arg| arg == "--version") {
                            b"version: 0.11.0\n".to_vec()
                        } else {
                            br#"{"comments":[]}"#.to_vec()
                        }
                    } else {
                        vec![]
                    };
                    Ok(Output { code: Some(0), stdout, stderr: vec![] })
                },
                on_path: &|program| program == "ast-grep" || program == "yamllint" || program == "shellcheck",
                raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(),
                base: None, only: &[], settings: &[],
            };
            assert!(crate::no_file_rules(&file, folder, ports).is_empty(), "{label}");
            let runs = crate::run_rules_counted_with::run_rules_counted_with(&file, folder, &[], &host, &[]);
            assert_eq!(runs.len(), if ast_only { 3 } else { 5 }, "{label}");
            for (run, (id, engine)) in runs.iter().zip([
                ("lone", Engine::AstGrep), ("shared-a", Engine::AstGrep),
                ("shared-b", Engine::AstGrep), ("yaml", Engine::Yamllint), ("shell", Engine::ShellCheck),
            ].into_iter().filter(|(_, engine)| !ast_only || *engine == Engine::AstGrep)) {
                let expected = if listing_fails {
                    RuleOutcome::Failed {
                        rule: id.into(), engine, code: Some(128), stderr: "bad index".into(), errors: vec![],
                    }
                } else {
                    RuleOutcome::Findings(vec![])
                };
                assert_eq!(run.rule, id, "{label}");
                if ast_only {
                    assert_eq!(run.engine, engine, "{label}: {id}");
                }
                assert_eq!(run.outcome, expected, "{label}: {id}");
                assert!(run.no_files.is_none(), "{label}: {id}");
            }
            assert_eq!(repo.calls(RepoCall::TrackedEntries), 1, "{label}");
            assert_eq!(repo.calls(RepoCall::UntrackedEntries), untracked, "{label}");
            assert_eq!(repo.calls(RepoCall::Top), 1, "{label}");
        }));
        if result.is_err() {
            eprintln!("{label}: FAILED");
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn one_untracked_listing_per_base_command() {
    let git_rules = "version = 1\n\
[[rule]]\nid = 'ratio'\nengine = 'git'\ncheck = 'test_ratio'\nfix = 'f'\n\
params = { max_ratio = 1.5, floor = 100, test_paths = ['tests/**'] }\n\
[[rule]]\nid = 'adds'\nengine = 'git'\ncheck = 'change_adds'\nfix = 'f'\n\
params = { changed = ['src/*.js'], adds = ['foo'] }\n";
    let other_rules = "[[rule]]\nid = 'ast'\nengine = 'ast-grep'\ncheck = 'names.yml'\nfix = 'f'\n\
params = { count = 'setup-vs-tests' }\n\
[[rule]]\nid = 'yaml'\nengine = 'yamllint'\ncheck = 'truthy'\nfix = 'f'\n";
    let mut failed = Vec::new();
    for (label, git_only, listing_fails, listings) in [
        ("base run", false, false, 1),
        ("git-only base run", true, false, 0),
        ("failed untracked listing", false, true, 1),
    ] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let folder = Path::new(crate::fake_top::FAKE_TOP);
            let repo = crate::fake_copy::fake_copy(&["src/a.js", "src/a.yml"]);
            let repo = if listing_fails {
                repo.with_failure(RepoCall::UntrackedEntries, RepoError::Failed {
                    message: "bad status".into(), exit_status: Some(128),
                })
            } else {
                repo
            };
            let files = ports_fakes::FakeFiles::new()
                .with_file(folder.join("names.yml"), "id: names\nlanguage: JavaScript\nrule:\n  pattern: foo()\n")
                .with_file(folder.join("src/a.js"), "foo();\n")
                .with_file(folder.join("src/a.yml"), "key: value\n");
            let text = if git_only { git_rules.to_owned() } else { format!("{git_rules}{other_rules}") };
            let file = RuleFile::parse(&text, folder).unwrap();
            let ports = crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() };
            let host = Host {
                ports, run: &|_| Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] }),
                on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(),
                base: Some("HEAD"), only: &[], settings: &[],
            };
            let git_runs: Vec<_> = if git_only || listing_fails {
                file.rules.iter().take(2).map(|rule| {
                    let hits = crate::engine_hits::engine_hits(rule, Ok(folder), &host, &[]);
                    crate::rule_run_of::rule_run_of(&file, rule, hits, &[], &[], None)
                }).collect()
            } else {
                vec![]
            };
            if listing_fails {
                for (run, id) in git_runs.iter().zip(["ratio", "adds"]) {
                    assert_eq!(run.outcome, RuleOutcome::Failed {
                        rule: id.into(), engine: Engine::Git, code: Some(128),
                        stderr: "bad status".into(), errors: vec![],
                    }, "{label}: {id}");
                }
            }
            let runs = if git_only {
                git_runs
            } else {
                assert!(crate::no_file_rules(&file, folder, ports).is_empty(), "{label}");
                crate::run_rules_counted_with::run_rules_counted_with(&file, folder, &[], &host, &[])
            };
            let expected_rules: &[(&str, Engine)] = if git_only {
                &[("ratio", Engine::Git), ("adds", Engine::Git)]
            } else {
                &[("ratio", Engine::Git), ("adds", Engine::Git), ("ast", Engine::AstGrep), ("yaml", Engine::Yamllint)]
            };
            assert_eq!(runs.len(), expected_rules.len(), "{label}");
            for (run, (id, engine)) in runs.iter().zip(expected_rules.iter().copied()) {
                let expected = if listing_fails {
                    RuleOutcome::Failed {
                        rule: id.into(), engine, code: Some(128), stderr: "bad status".into(), errors: vec![],
                    }
                } else {
                    RuleOutcome::Findings(vec![])
                };
                assert_eq!(run.rule, id, "{label}");
                assert_eq!(run.outcome, expected, "{label}: {id}");
                assert!(run.no_files.is_none(), "{label}: {id}");
            }
            assert_eq!(repo.calls(RepoCall::TrackedEntries), listings, "{label}");
            assert_eq!(repo.calls(RepoCall::UntrackedEntries), 1, "{label}");
        }));
        if result.is_err() {
            eprintln!("{label}: FAILED");
            failed.push(label);
        } else {
            eprintln!("{label}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
