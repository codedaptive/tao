use std::collections::{BTreeMap, BTreeSet};

use super::generated_files::generated_files;

#[test]
fn generated_files_cover_three_languages_and_change_every_tenth_path() {
    let [base, changed] = [false, true].map(|after| {
        let files = generated_files(after);
        assert_eq!(files.len(), 1000, "file count with changed={after}");
        let by_path: BTreeMap<_, _> = files.into_iter().collect();
        assert_eq!(by_path.len(), 1000, "distinct paths with changed={after}");
        by_path
    });
    let mut differences = BTreeSet::new();
    for (suffix, count, token) in [
        (".rs", 334, ".unwrap()"),
        (".py", 333, "== None"),
        (".swift", 333, "as! Int"),
    ] {
        let rows = base.iter().filter(|(path, _)| path.ends_with(suffix));
        assert_eq!(rows.clone().count(), count, "base {suffix} count");
        for (path, text) in rows {
            assert!(text.contains(token), "{path} lacks {token}");
            if suffix == ".rs" {
                assert!(text.contains("is_paid: bool"), "{path} lacks stored bool");
            }
            let next = changed.get(path).unwrap_or_else(|| panic!("missing {path}"));
            if next != text {
                let extra = next.strip_prefix(text).unwrap_or_else(|| panic!("{path} lost base text"));
                assert!(extra.contains(token), "{path} did not append {token}");
                differences.insert(path.clone());
            }
        }
    }
    let expected: BTreeSet<_> = (0..1000)
        .step_by(30)
        .map(|n| format!("src/m{n:04}.rs"))
        .chain((10..1000).step_by(30).map(|n| format!("py/m{n:04}.py")))
        .chain((20..1000).step_by(30).map(|n| format!("Sources/M{n:04}.swift")))
        .collect();
    assert_eq!(differences.len(), 100, "changed path count");
    assert_eq!(differences, expected, "exact paths changed since base");
}
