// codechi:test zut
//! ZUT for check_restore.rs: each refusal of a rename and of a cut, and the restores that go ahead, over facts
//! written by hand (SPEC-engine-settings, 3).

use super::check_restore::check_restore;
use super::restore_facts::RestoreFacts;
use super::restore_refusal::RestoreRefusal;
use crate::home_files::ImportRecord;

fn record(settings: &str, renamed: Option<&str>, cut_to: Option<&str>) -> ImportRecord {
    ImportRecord {
        time: "2023-11-14T22:13:20Z".to_string(),
        folder: "/p".to_string(),
        rules: "/p/tao.toml".to_string(),
        settings: settings.to_string(),
        renamed: renamed.map(str::to_string),
        cut_to: cut_to.map(str::to_string),
        cut: Vec::new(),
        written: Vec::new(),
    }
}

fn facts(old_there: bool, settings_there: bool, pyproject: Result<Option<&str>, &str>) -> RestoreFacts {
    RestoreFacts {
        old_there,
        settings_there,
        ruff_files_there: Vec::new(),
        between_files: Vec::new(),
        pyproject_not_file: None,
        pyproject: pyproject.map(|text| text.map(str::to_string)).map_err(str::to_string),
    }
}

fn refused(what: &str, fix: &str) -> Result<(), RestoreRefusal> {
    Err(RestoreRefusal { what: what.to_string(), fix: fix.to_string() })
}

#[test]
fn check_restore_rows() {
    let rename = record("/p/ruff.toml", Some("/p/ruff.toml.old"), None);
    let cut = record("/p/pyproject.toml", None, Some("/p/pyproject.toml.ruff.old"));
    let linked = RestoreFacts {
        pyproject_not_file: Some("/p/pyproject.toml is a symbolic link".to_string()),
        ..facts(true, true, Ok(Some("")))
    };
    let deep = ImportRecord { rules: "/p/a/b/tao.toml".to_string(), ..record("/p/ruff.toml", Some("/p/ruff.toml.old"), None) };
    let between = vec!["/p/a/b/pyproject.toml".to_string(), "/p/a/ruff.toml".to_string()];
    let bare = ImportRecord { rules: "tao.toml".to_string(), ..record("/p/ruff.toml", Some("/p/ruff.toml.old"), None) };
    let rows = [
        (
            "rename, bare rule-file name: its folder is .",
            &bare,
            RestoreFacts { between_files: vec!["/p/a/ruff.toml".to_string()], ..facts(true, false, Ok(None)) },
            refused(
                "/p/a/ruff.toml is there, between . and /p/ruff.toml, and the search reaches it before /p/ruff.toml",
                "move /p/a/ruff.toml aside, then run the command again",
            ),
        ),
        (
            "rename, settings files between the rule file and the settings file",
            &deep,
            RestoreFacts { between_files: between.clone(), ..facts(true, false, Ok(None)) },
            refused(
                "/p/a/b/pyproject.toml is there, between /p/a/b and /p/ruff.toml, and the search reaches it before /p/ruff.toml",
                "move /p/a/b/pyproject.toml aside, then run the command again",
            ),
        ),
        (
            "rename, same-folder .ruff.toml wins over a file between",
            &deep,
            RestoreFacts {
                ruff_files_there: vec!["/p/.ruff.toml".to_string()],
                between_files: between,
                ..facts(true, false, Ok(None))
            },
            refused(
                "/p/.ruff.toml is there, and ruff reads it before /p/ruff.toml",
                "move /p/.ruff.toml aside, then run the command again",
            ),
        ),
        ("rename, nothing between", &deep, facts(true, false, Ok(None)), Ok(())),
        ("rename, another settings file left", &rename, facts(true, false, Ok(None)), Ok(())),
        (
            "rename, higher precedence .ruff.toml",
            &rename,
            RestoreFacts { ruff_files_there: vec!["/p/.ruff.toml".to_string()], ..facts(true, false, Ok(None)) },
            refused(
                "/p/.ruff.toml is there, and ruff reads it before /p/ruff.toml",
                "move /p/.ruff.toml aside, then run the command again",
            ),
        ),
        (
            "rename, lower precedence ruff.toml left",
            &record("/p/.ruff.toml", Some("/p/.ruff.toml.old"), None),
            RestoreFacts { ruff_files_there: vec!["/p/ruff.toml".to_string()], ..facts(true, false, Ok(None)) },
            Ok(()),
        ),
        (
            "cut, higher precedence .ruff.toml",
            &cut,
            RestoreFacts { ruff_files_there: vec!["/p/.ruff.toml".to_string()], ..facts(true, true, Ok(Some("[project]\nname = \"x\"\n"))) },
            refused(
                "/p/.ruff.toml is there, and ruff reads it before /p/pyproject.toml",
                "move /p/.ruff.toml aside, then run the command again",
            ),
        ),
        (
            "cut, higher precedence ruff.toml",
            &cut,
            RestoreFacts { ruff_files_there: vec!["/p/ruff.toml".to_string()], ..facts(true, true, Ok(Some("[project]\nname = \"x\"\n"))) },
            refused(
                "/p/ruff.toml is there, and ruff reads it before /p/pyproject.toml",
                "move /p/ruff.toml aside, then run the command again",
            ),
        ),
        (
            "cut, both higher precedence files",
            &cut,
            RestoreFacts { ruff_files_there: vec!["/p/.ruff.toml".to_string(), "/p/ruff.toml".to_string()], ..facts(true, true, Ok(Some("[project]\nname = \"x\"\n"))) },
            refused(
                "/p/.ruff.toml is there, and ruff reads it before /p/pyproject.toml",
                "move /p/.ruff.toml aside, then run the command again",
            ),
        ),
        (
            "cut, link before higher precedence file",
            &cut,
            RestoreFacts {
                pyproject_not_file: Some("/p/pyproject.toml is a symbolic link".to_string()),
                ruff_files_there: vec!["/p/.ruff.toml".to_string()],
                ..facts(true, true, Ok(Some("")))
            },
            refused(
                "/p/pyproject.toml is a symbolic link",
                "replace /p/pyproject.toml with the file itself, then run the command again",
            ),
        ),
        (
            "rename, settings path back",
            &rename,
            facts(true, true, Ok(None)),
            refused(
                "a ruff settings file is there: /p/ruff.toml",
                "move /p/ruff.toml aside (or that table out), then run the command again",
            ),
        ),
        (
            "rename, .old gone",
            &rename,
            facts(false, false, Ok(None)),
            refused("/p/ruff.toml.old is gone", "put /p/ruff.toml.old back, then run the command again"),
        ),
        ("cut, clean", &cut, facts(true, true, Ok(Some("[project]\nname = \"x\"\n"))), Ok(())),
        ("cut, text that does not parse", &cut, facts(true, true, Ok(Some("[tool.ruff\n"))), Ok(())),
        (
            "cut, [tool.ruff] back",
            &cut,
            facts(true, true, Ok(Some("[tool.ruff]\nline-length = 100\n"))),
            refused(
                "/p/pyproject.toml holds a [tool.ruff] table",
                "move /p/pyproject.toml aside (or that table out), then run the command again",
            ),
        ),
        (
            "cut, pyproject gone",
            &cut,
            facts(true, false, Ok(None)),
            refused("/p/pyproject.toml is gone", "put /p/pyproject.toml back, then run the command again"),
        ),
        (
            "cut, pyproject a link",
            &cut,
            linked,
            refused(
                "/p/pyproject.toml is a symbolic link",
                "replace /p/pyproject.toml with the file itself, then run the command again",
            ),
        ),
        (
            "cut, pyproject unreadable",
            &cut,
            facts(true, true, Err("permission denied")),
            refused(
                "cannot read /p/pyproject.toml: permission denied",
                "Fix the cause above, then run the command again.",
            ),
        ),
        (
            "no .old recorded",
            &record("/p/ruff.toml", None, None),
            facts(true, true, Ok(None)),
            refused(
                "the import of /p records no .old file",
                "put /p/ruff.toml back by hand, then remove that import's line",
            ),
        ),
    ];
    for (name, record, facts, want) in rows {
        assert_eq!(check_restore(record, &facts), want, "{name}");
    }
}
