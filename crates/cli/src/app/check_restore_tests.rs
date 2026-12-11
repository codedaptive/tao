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
    let rows = [
        ("rename, another settings file left", &rename, facts(true, false, Ok(None)), Ok(())),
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
