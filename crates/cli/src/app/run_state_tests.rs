// codechi:test zut
use super::run_state::run_state;
use crate::args::StateArgs;
use std::path::Path;

#[test]
fn control_escape_show_json_home_round_trip() {
    let home = "/missing-\u{7f}\u{9b}";
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_state(&StateArgs::Show { json: true }, Some(Path::new(home)), &ports_fakes::FakeFiles::new(), &mut out, &mut err);
    assert_eq!(code, 0);
    assert!(err.is_empty());
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("\\u007f\\u009b"), "{out:?}");
    assert!(!out.contains('\u{7f}') && !out.contains('\u{9b}'), "{out:?}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(Path::new(value["state_folder"].as_str().unwrap()), Path::new(home).join(".local").join("state").join("cctao").as_path());
}

#[test]
fn show_reports_output_failure() {
    for json in [false, true] {
        let mut out = super::failing_out::FailingOut::after(0);
        let mut err = Vec::new();
        let code = run_state(&StateArgs::Show { json }, None, &ports_fakes::FakeFiles::new(), &mut out, &mut err);
        assert_eq!(code, 2, "json={json}");
        assert_eq!(err, b"cctao: cannot write the report: disk full\n", "json={json}");
    }
}

#[test]
fn switch_requires_home() {
    for (case, home) in [("missing", None), ("empty", Some(Path::new("")))] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_state(&StateArgs::Set { on: true }, home, &ports_fakes::FakeFiles::new(), &mut out, &mut err), 2, "{case}");
        assert!(out.is_empty(), "{case}");
        assert!(String::from_utf8(err).unwrap().contains("next:"), "{case}");
    }
}
