// codechi:test zit
//! Unit tests for kit_loosenings.rs, on rule files built here: a kit narrowed or widened, reordered, unchanged, added or
//! deleted.

use super::kit_loosenings::kit_loosenings;
use super::{Loosening, LooseningKind};
use crate::{Kit, RuleFile};
use std::path::PathBuf;

fn kit(name: &str, paths: &[&str]) -> Kit {
    Kit { name: name.to_string(), paths: paths.iter().map(|path| path.to_string()).collect(), owner: None, scope: None }
}

fn file(kits: Vec<Kit>) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.kits = kits;
    file
}

fn changed(about: &str, before: &str, after: &str) -> Loosening {
    Loosening {
        kind: LooseningKind::KitChanged,
        about: about.to_string(),
        before: Some(before.to_string()),
        after: Some(after.to_string()),
    }
}

#[test]
fn kits_whose_paths_differ_are_found() {
    let rows = [
        (
            "narrowed and widened",
            vec![kit("core", &["src/**", "lib/**"]), kit("app", &["app/**"])],
            vec![kit("app", &["app/**", "ui/**"]), kit("core", &["src/**"])],
            vec![changed("core", "src/**, lib/**", "src/**"), changed("app", "app/**", "app/**, ui/**")],
        ),
        ("reordered only", vec![kit("core", &["src/**", "lib/**"])], vec![kit("core", &["lib/**", "src/**"])], vec![]),
        ("unchanged", vec![kit("core", &["src/**"])], vec![kit("core", &["src/**"])], vec![]),
        ("kit added", vec![], vec![kit("core", &["src/**"])], vec![]),
        ("kit deleted", vec![kit("core", &["src/**"])], vec![], vec![]),
    ];
    for (case, base, now, expected) in rows {
        assert_eq!(kit_loosenings(&file(base), &file(now)), expected, "{case}");
    }
}
