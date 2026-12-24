// codechi:test zut
use crate::markdownlint_cli2::MARKDOWNLINT;
use crate::ruff::RUFF;
use crate::swiftlint::SWIFTLINT;
use crate::union_operands;
use procio::Cmd;
use std::ffi::OsString;

#[test]
fn markdownlint_and_swiftlint_combine_files_after_the_pick() {
    let run = |args: &[&str], at| {
        (Cmd { args: args.iter().map(OsString::from).collect(), ..Cmd::new("markdownlint-cli2") }, at)
    };
    let first = run(&["--no-globs", "--config", "one.cjs", ":b.md", ":c.md"], 2);
    let second = run(&["--config", "two.cjs", ":a.md", ":b.md"], 1);
    for (case, entry, runs, want) in [
        ("overlap", &MARKDOWNLINT, vec![first.clone(), second], Some(vec![":a.md", ":b.md", ":c.md"])),
        ("single", &MARKDOWNLINT, vec![first], Some(vec![":b.md", ":c.md"])),
        (
            "swiftlint", &SWIFTLINT,
            vec![
                run(&["lint", "--only-rule=force_cast", "--config=lint.yml", "./B.swift"], 1),
                run(&["lint", "--only-rule=force_try", "--config=lint.yml", "./A.swift", "./B.swift"], 1),
            ],
            Some(vec!["--config=lint.yml", "./A.swift", "./B.swift"]),
        ),
        ("ruff", &RUFF, vec![run(&["--select=F401", "a.py"], 0)], None),
    ] {
        assert_eq!(union_operands(entry, &runs), want.map(|files| files.into_iter().map(OsString::from).collect()), "{case}");
    }
}
