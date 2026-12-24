// codechi:test zut
use super::{silencer_args, Silencer, SilencerSource};
use std::ffi::OsString;

fn silencer(glob: Option<&str>, selectors: &[&str]) -> Silencer {
    Silencer { source: SilencerSource::Tao, file: None, setting: "ignore".into(), glob: glob.map(str::to_string), selectors: selectors.iter().map(|s| s.to_string()).collect() }
}

#[test]
fn silencer_args_forms_one_override() {
    let rows = [
        ("none", vec![], None),
        ("empty glob list", vec![silencer(Some("tests/*"), &[])], Some(r#"--config=lint.extend-per-file-ignores = {"tests/*" = []}"#)),
        ("ignore", vec![silencer(None, &["E711"])], Some(r#"--config=lint.extend-per-file-ignores = {"*" = ["E711"]}"#)),
        ("ignore and glob", vec![silencer(None, &["E711"]), silencer(Some("main.py"), &["F401"])], Some(r#"--config=lint.extend-per-file-ignores = {"*" = ["E711"], "main.py" = ["F401"]}"#)),
        ("quoted glob", vec![silencer(Some("a\"b"), &["F401"])], Some(r#"--config=lint.extend-per-file-ignores = {"a\"b" = ["F401"]}"#)),
        ("star merged", vec![silencer(None, &["E7"]), silencer(Some("*"), &["F401", "E7"])], Some(r#"--config=lint.extend-per-file-ignores = {"*" = ["E7", "F401"]}"#)),
        ("repeated glob", vec![silencer(Some("a"), &["F401"]), silencer(Some("b"), &["E7"]), silencer(Some("a"), &["F401", "F841"])], Some(r#"--config=lint.extend-per-file-ignores = {"a" = ["F401", "F841"], "b" = ["E7"]}"#)),
    ];
    for (name, input, expected) in rows {
        assert_eq!(silencer_args(&input), expected.into_iter().map(OsString::from).collect::<Vec<_>>(), "{name}");
    }
}
