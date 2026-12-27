// codechi:test zut
use super::{run_change_adds_with, GIT};
use crate::host::Host;
use crate::types::Stop;
use rules::{RelPath, Rule, RuleFile};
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
fn run_change_adds_with_carries_uncertainty() {
    use crate::types::Uncertain;
    use rules::Engine;

    for (name, params, base, paths, only, expected) in [
        ("two paths", r#"changed = ["**/*.md"], adds = ["TODO"]"#, Some("abc"), vec!["docs/a.md", "docs/b.md"], vec![], vec!["docs/a.md", "docs/b.md"]),
        ("no base", r#"changed = ["**/*.md"], adds = ["TODO"]"#, None, vec![], vec![], vec![]),
        ("param error", r#"changed = ["**/*.md"]"#, Some("abc"), vec![], vec![], vec![]),
        ("only exact file", r#"changed = ["**/*.md"], adds = ["TODO"]"#, Some("abc"), vec!["docs/a.md", "docs/b.md"], vec!["docs/a.md"], vec!["docs/a.md"]),
        ("only directory", r#"changed = ["**/*.md"], adds = ["TODO"]"#, Some("abc"), vec!["docs/a.md", "docs/b.md"], vec!["docs"], vec!["docs/a.md", "docs/b.md"]),
        ("only partial path boundary", r#"changed = ["**/*.md"], adds = ["TODO"]"#, Some("abc"), vec!["docs/a.md", "docs/b.md"], vec!["docs/a"], vec![]),
        ("pure rename or mode change", r#"changed = ["**/*.md"], adds = ["TODO"]"#, Some("abc"), vec!["docs/renamed.md"], vec![], vec!["docs/renamed.md"]),
    ] {
        let prior = Uncertain { rule: "prior".into(), engine: Engine::Git, path: RelPath::new("prior"), why: "prior".into() };
        let uncertain = Cell::new(vec![prior.clone()]);
        let only: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &|_| unreachable!(), on_path: &|_| true,
            raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &uncertain, base, only: &only, settings: &[] };
        let got = run_change_adds_with(&|_, _, _| Ok((vec![], paths.iter().map(|path| RelPath::new(path)).collect())), &GIT, &rule(params), Path::new(FOLDER), &host);
        if name == "no base" || name == "param error" { assert!(got.is_err(), "{name}"); } else { assert_eq!(got, Ok(vec![]), "{name}"); }
        let mut want = vec![prior];
        for path in expected {
            want.push(Uncertain { rule: "r".into(), engine: Engine::Git, path: RelPath::new(path), why: "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so the change check saw none in it".into() });
        }
        assert_eq!(uncertain.into_inner(), want, "{name}");
    }
}

#[test]
fn run_change_adds_with_validates_before_reading_and_filters_paths() {
    enum Expected {
        Filter,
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
        (
            "only matching paths in scope",
            r#"changed = ["**/*.md"], adds = ["TODO"]"#,
            Some("abc123"),
            Expected::Filter,
        ),
    ] {
        let raw_chars = Cell::new(None);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|_| unreachable!("{name}"),
            on_path: &|_| true,
            raw_chars: &raw_chars,
            skipped: &Default::default(),
            uncertain: &Default::default(),
            base,
            only: &[],
            settings: &[],
        };
        let selected = Cell::new(None);
        let got = run_change_adds_with(&|_, _, keep| {
            selected.set(Some(["docs/a.md", "src/a.md", "docs/a.txt"].map(|p| keep(&RelPath::new(p)))));
            Ok((vec![], vec![]))
        }, &GIT, &rule(params), Path::new(FOLDER), &host);
        assert_eq!(raw_chars.get(), None, "{name}");
        if matches!(expected, Expected::Filter) {
            assert_eq!(selected.get(), Some([true, false, false]), "{name}");
            assert_eq!(got, Ok(vec![]), "{name}");
            continue;
        }
        assert_eq!(selected.get(), None, "{name}");
        let Err(Stop::Failed { code: None, stderr }) = got else { panic!("{name}: {got:?}") };
        match expected {
            Expected::Filter => unreachable!(),
            Expected::Exact(text) => assert_eq!(stderr, text, "{name}"),
            Expected::Prefix(prefix) => assert!(stderr.starts_with(prefix), "{name}: {stderr}"),
        }
    }
}
