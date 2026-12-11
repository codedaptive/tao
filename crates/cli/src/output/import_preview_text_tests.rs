//! ZUT for output/import_preview_text.rs: the exact `--dry-run` text for a rename and for a pyproject.toml cut, with
//! the settings files not read and the entries not carried.

use super::import_preview_text::import_preview_text;
use crate::ruff_import::pyproject::CutPiece;
use crate::ruff_import::settings::RuleFileEdit;
use std::path::{Path, PathBuf};

fn edit(added: &[(&str, &str)]) -> RuleFileEdit {
    RuleFileEdit { text: String::new(), added: added.iter().map(|(w, l)| (w.to_string(), l.to_string())).collect() }
}

#[test]
fn import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried() {
    let pieces = [
        CutPiece { offset: 42, bytes: "[tool.ruff]\nline-length = 100\n\n".to_string(), after: Some("[project]".to_string()) },
        CutPiece { offset: 120, bytes: "[tool.ruff.lint]\nselect = [\"E\"]\n".to_string(), after: Some("[tool.black]".to_string()) },
    ];
    let others = [PathBuf::from("/r/pyproject.toml")];
    let rows: Vec<(&str, String, &str)> = vec![
        (
            "rename, with a settings file not read and entries not carried",
            import_preview_text(
                Path::new("/r/tao.toml"),
                &edit(&[("rule ruff-e", "[[rule]]\nid = \"ruff-e\"\n"), ("params of ruff-x", "params.ignore = [\"E501\"]")]),
                None,
                Some((Path::new("/r/ruff.toml"), Path::new("/r/ruff.toml.old"))),
                None,
                (Path::new("/r/ruff.toml"), &others),
                &["ignore W291".to_string(), "per-file-ignores tests/*.py D100".to_string()],
            ),
            "would add to /r/tao.toml:\n\
             \x20 rule ruff-e:\n\
             \x20   [[rule]]\n\
             \x20   id = \"ruff-e\"\n\
             \x20 params of ruff-x:\n\
             \x20   params.ignore = [\"E501\"]\n\
             would rename /r/ruff.toml to /r/ruff.toml.old\n\
             not read: /r/pyproject.toml (ruff reads /r/ruff.toml first)\n\
             not carried (no imported rule's check covers it): ignore W291\n\
             not carried (no imported rule's check covers it): per-file-ignores tests/*.py D100\n\
             nothing was changed (--dry-run)\n",
        ),
        (
            "cut, with tao-ruff.toml",
            import_preview_text(
                Path::new("/r/tao.toml"),
                &edit(&[("rule ruff-e", "[[rule]]\nid = \"ruff-e\"\n")]),
                Some((Path::new("/r/tao-ruff.toml"), "line-length = 100\n")),
                None,
                Some((Path::new("/r/pyproject.toml"), Path::new("/r/pyproject.toml.ruff.old"), &pieces)),
                (Path::new("/r/pyproject.toml"), &[]),
                &[],
            ),
            "would add to /r/tao.toml:\n\
             \x20 rule ruff-e:\n\
             \x20   [[rule]]\n\
             \x20   id = \"ruff-e\"\n\
             would write /r/tao-ruff.toml:\n\
             \x20   line-length = 100\n\
             would cut from /r/pyproject.toml into /r/pyproject.toml.ruff.old:\n\
             \x20 at byte 42:\n\
             \x20   [tool.ruff]\n\
             \x20   line-length = 100\n\
             \n\
             \x20 at byte 120:\n\
             \x20   [tool.ruff.lint]\n\
             \x20   select = [\"E\"]\n\
             nothing was changed (--dry-run)\n",
        ),
    ];
    for (name, got, want) in rows {
        assert_eq!(got, want, "{name}");
    }
}
