// codechi:test zit
use super::super::{import_world::ImportWorld, run_import::run_import, BaselineWorld};
use super::home::Home;
use crate::args::{ImportArgs, ImportMode};
use std::fs;

#[test]
fn import_preconditions_and_empty_restore() {
    for (case, mode, code, token) in [
        ("outside", ImportMode::Restore, 2, "--rules"),
        ("no rules", ImportMode::Import, 2, "tao.toml"),
        ("no home", ImportMode::Restore, 2, "next:"),
        ("empty", ImportMode::Restore, 0, "imports.jsonl"),
        ("blocked", ImportMode::Restore, 1, "imports.jsonl"),
    ] {
        let repo = if case == "outside" { Home::new() } else { Home((BaselineWorld::real().make_folder)().unwrap()) };
        let home = Home::new();
        if case == "blocked" { fs::create_dir_all(home.0.join(".local/state/cctao/imports.jsonl")).unwrap(); }
        let mut world = ImportWorld::real();
        world.home = (case != "no home").then(|| home.0.clone());
        let args = ImportArgs { mode, rules: None };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_import(&args, &repo.0, &world, &mut out, &mut err), code, "{case}");
        let text = String::from_utf8(if code == 0 { out } else { err }).unwrap();
        assert!(text.contains(token), "{case}: {text}");
    }
}
