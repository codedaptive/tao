// codechi:test zut
//! ZUT for import_record_of.rs: the record of a rename import and of a cut import, the hashes taken from FNV-1a 64's
//! published vectors ("" cbf29ce484222325, "a" af63dc4c8601ec8c, "foobar" 85944171f73967e8).

use super::import_plan::ImportPlan;
use super::import_record_of::import_record_of;
use crate::home_files::{ImportRecord, WrittenFile};
use crate::ruff_import::pyproject::{CutPiece, RuffCut};
use crate::ruff_import::settings::{ImportRules, RuleFileEdit};
use std::path::PathBuf;

const EMPTY: &str = "fnv1a64:cbf29ce484222325";
const A: &str = "fnv1a64:af63dc4c8601ec8c";
const FOOBAR: &str = "fnv1a64:85944171f73967e8";

fn plan(settings: &str, old: &str, cut: Option<RuffCut>, tao_ruff: bool) -> ImportPlan {
    ImportPlan {
        rules: PathBuf::from("/p/sub/tao.toml"),
        top: PathBuf::from("/p"),
        original: "version = 1\n".to_string(),
        edit: RuleFileEdit { text: "a".to_string(), added: Vec::new() },
        planned: ImportRules::default(),
        settings: PathBuf::from(settings),
        tao_ruff: tao_ruff.then(|| (PathBuf::from("/p/sub/tao-ruff.toml"), String::new())),
        old: PathBuf::from(old),
        cut,
    }
}

fn written(files: &[(&str, &str)]) -> Vec<WrittenFile> {
    files.iter().map(|(path, hash)| WrittenFile { path: path.to_string(), hash: hash.to_string() }).collect()
}

#[test]
fn import_record_of_rows() {
    let pieces = vec![
        CutPiece { offset: 3, bytes: "foo".to_string(), after: None },
        CutPiece { offset: 9, bytes: "bar".to_string(), after: Some("[project]".to_string()) },
    ];
    let record = |renamed: Option<&str>, cut_to: Option<&str>, settings: &str, cut: Vec<CutPiece>, files| ImportRecord {
        time: "2023-11-14T22:13:20Z".to_string(),
        folder: "/p".to_string(),
        rules: "/p/sub/tao.toml".to_string(),
        settings: settings.to_string(),
        renamed: renamed.map(str::to_string),
        cut_to: cut_to.map(str::to_string),
        cut,
        written: written(files),
    };
    let rows = [
        (
            "rename without tao-ruff",
            plan("/p/ruff.toml", "/p/ruff.toml.old", None, false),
            record(Some("/p/ruff.toml.old"), None, "/p/ruff.toml", Vec::new(), &[("/p/sub/tao.toml", A)]),
        ),
        (
            "rename with tao-ruff",
            plan("/p/ruff.toml", "/p/ruff.toml.old", None, true),
            record(
                Some("/p/ruff.toml.old"),
                None,
                "/p/ruff.toml",
                Vec::new(),
                &[("/p/sub/tao.toml", A), ("/p/sub/tao-ruff.toml", EMPTY)],
            ),
        ),
        (
            "cut with tao-ruff",
            plan(
                "/p/pyproject.toml",
                "/p/pyproject.toml.ruff.old",
                Some(RuffCut { kept: "a".into(), pieces: pieces.clone() }),
                true,
            ),
            record(
                None,
                Some("/p/pyproject.toml.ruff.old"),
                "/p/pyproject.toml",
                pieces.clone(),
                &[
                    ("/p/sub/tao.toml", A),
                    ("/p/sub/tao-ruff.toml", EMPTY),
                    ("/p/pyproject.toml.ruff.old", FOOBAR),
                    ("/p/pyproject.toml", A),
                ],
            ),
        ),
        (
            "cut without tao-ruff",
            plan(
                "/p/pyproject.toml",
                "/p/pyproject.toml.ruff.old",
                Some(RuffCut { kept: String::new(), pieces: pieces.clone() }),
                false,
            ),
            record(
                None,
                Some("/p/pyproject.toml.ruff.old"),
                "/p/pyproject.toml",
                pieces.clone(),
                &[("/p/sub/tao.toml", A), ("/p/pyproject.toml.ruff.old", FOOBAR), ("/p/pyproject.toml", EMPTY)],
            ),
        ),
    ];
    for (case, plan, want) in rows {
        assert_eq!(import_record_of(&plan, 1_700_000_000), want, "{case}");
    }
}
