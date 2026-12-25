// codechi:test zit
use crate::app::remove_case::remove_case;
use std::fs;

#[test]
fn remove_case_takes_only_a_baseline_holder() {
    let root = super::home::Home::new();
    let rows = [
        ("cctao-baseline-made", false, (true, false, false, false)),
        ("plain", false, (true, false, true, false)),
        ("cctao-baseline-occupied", true, (false, false, true, true)),
    ];
    let mut failures = Vec::new();
    for (name, occupied, expected) in rows {
        let holder = root.0.join(name);
        let case = holder.join("case");
        fs::create_dir_all(&case).unwrap();
        fs::write(case.join("file"), "text").unwrap();
        if occupied {
            fs::write(holder.join("other"), "text").unwrap();
        }
        let result = remove_case(&case);
        let actual = (result.is_ok(), case.exists(), holder.exists(), holder.join("other").exists());
        if actual != expected {
            failures.push(format!("{name}: {actual:?}, expected {expected:?}, result {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
