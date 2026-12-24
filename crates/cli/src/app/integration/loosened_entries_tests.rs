// codechi:test zit
use super::real_clock::real_clock;
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::app::{loosened_entries::loosened_entries, BaselineWorld, RulesWorld};
use report::Oid;
use rules::{Engine, Rule, RuleFile};
use super::approval_check_at_tests::{signed_world, CHANGE, POLICY};
use super::read_history_tests::id;
use ports::RepoError;
use std::path::{Path, PathBuf};

#[test]
fn conditions_signature_error() {
    let world = RulesWorld {
        rev_parse: &|folder, name| {
            assert_eq!((folder, name), (Path::new("."), "HEAD"), "bare filename");
            Ok(Some(id("b")))
        },
        toplevel: &|_| panic!("signature failure must stop before settings"),
        ..signed_world()
    };
    let base = RuleFile::parse(POLICY, Path::new(".")).unwrap();
    let now = RuleFile::parse(CHANGE, Path::new(".")).unwrap();
    let got = loosened_entries(&world, Path::new("tao.toml"), (&id("a"), "v1"), (&base, &now));
    let Err(error) = got else { panic!("signature") };
    assert!(error.what.contains("signature-error") && error.what.contains("v1"));
}

#[test]
fn conditions_file_errors() {
    let home = Home::new();
    for case in ["named attribution", "top", "settings", "ruff attribution"] {
        let mut file = RuleFile::new(home.0.clone());
        file.rules.push(if case == "named attribution" {
            Rule::new("q", Engine::AstGrep, "check.yml")
        } else {
            Rule::new("q", Engine::Ruff, "F401")
        });
        let world = RulesWorld {
            toplevel: &|_| if case == "top" { Err(RepoError::Failed { message: "top-error".into(), exit_status: None }) } else { Ok(home.0.clone()) },
            blob_at: &|_, oid, name| {
                if name == "tao.toml" { return Ok(None); }
                if case == "settings" { return Err(RepoError::Failed { message: "settings-error".into(), exit_status: None }); }
                if *oid == id("b") { return Err(RepoError::Failed { message: "attribution-error".into(), exit_status: None }); }
                Ok(None)
            },
            now_bytes: &|_| Some(b"changed".to_vec()),
            ..signed_world()
        };
        let got = loosened_entries(&world, &home.0.join("tao.toml"), (&id("a"), "v1"), (&file, &file));
        let Err(error) = got else { panic!("{case}") };
        let token = match case { "top" => "top-error", "settings" => "settings-error", _ => "attribution-error" };
        assert!(error.what.contains(token) && error.what.contains("v1"), "{case}: {}", error.what);
    }
}

#[test]
fn conditions_missing_paths() {
    let home = Home::new();
    std::fs::create_dir(home.0.join("present")).unwrap();
    for (case, top, folder) in [
        ("nearest", home.0.clone(), home.0.join("present/../missing")),
        ("no ancestor", PathBuf::from("absent-virtual-top"), PathBuf::from("absent-virtual-top/missing")),
    ] {
        let mut file = RuleFile::new(folder.clone());
        file.rules.push(Rule::new("q", Engine::Ruff, "F401"));
        let world = RulesWorld {
            toplevel: &|_| Ok(top.clone()), commits_between: &|_, _, _| Ok(vec![]),
            blob_at: &|_, _, _| Ok(None),
            now_bytes: &|path| (path == top.join("ruff.toml")).then(Vec::new),
            ..signed_world()
        };
        let got = loosened_entries(&world, &folder.join("tao.toml"), (&id("a"), "v1"), (&file, &file)).unwrap();
        assert_eq!(got.len(), 1, "{case}");
        assert_eq!(got[0].loosening.after.as_deref(), Some("../ruff.toml"), "{case}");
    }
}

#[test]
fn head_errors() {
    let repo = Home((BaselineWorld::real(real_ports(), real_report_ports()).make_folder)().unwrap());
    let base = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let rules = RuleFile::new(repo.0.clone());
    for (label, file, token) in [("unborn", "tao.toml", "HEAD"), ("missing folder", "missing/tao.toml", "'old'")] {
        let got = loosened_entries(&RulesWorld::real(real_ports(), real_clock()), &repo.0.join(file), (&base, "old"), (&rules, &rules));
        let Err(error) = got else { panic!("{label}") };
        assert!(error.what.contains(token) && error.fix.contains("--base"), "{label}");
    }
}
