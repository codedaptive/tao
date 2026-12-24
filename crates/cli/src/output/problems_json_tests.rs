// codechi:test zut
//! ZUT for problems_json.rs: the object holds the rule file and each problem in order.

use super::problems_json;
use serde_json::json;
use std::path::Path;

#[test]
fn problems_in_order_with_their_fields() {
    let problems = vec![
        rules::Problem { line: 1, col: 11, what: "version must be 1".to_string(), fix: "Write version = 1.".to_string() },
        rules::Problem { line: 3, col: 1, what: "unknown key".to_string(), fix: "Remove the key.".to_string() },
    ];
    assert_eq!(
        problems_json(Path::new("repo/tao.toml"), &problems),
        json!({
            "rule_file": "repo/tao.toml",
            "problems": [
                {"line": 1, "col": 11, "what": "version must be 1", "fix": "Write version = 1."},
                {"line": 3, "col": 1, "what": "unknown key", "fix": "Remove the key."},
            ],
        })
    );
}

#[test]
fn no_problems_is_an_empty_list() {
    assert_eq!(problems_json(Path::new("t.toml"), &[]), json!({"rule_file": "t.toml", "problems": []}));
}

#[test]
fn outside_strings_escape_control_characters() {
    for (control, raw, escaped) in [("esc", "\u{1b}", r"\u001b"), ("nul", "\0", r"\u0000"), ("cr", "\r", r"\r")] {
        for (field, pointer) in [("rule file path", "/rule_file"), ("problem what", "/problems/0/what"), ("problem fix", "/problems/0/fix")] {
            let case = format!("{control} in {field}");
            let input = format!("before{raw}after");
            let path = if field == "rule file path" { input.as_str() } else { "tao.toml" };
            let problem = rules::Problem {
                line: 1, col: 1,
                what: (if field == "problem what" { input.as_str() } else { "what" }).to_string(),
                fix: (if field == "problem fix" { input.as_str() } else { "fix" }).to_string(),
            };
            let text = problems_json(Path::new(path), &[problem]).to_string();
            assert!(text.contains(escaped), "{case}: missing escape");
            assert!(!text.contains(raw), "{case}: raw control character");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(parsed.pointer(pointer).and_then(|v| v.as_str()), Some(input.as_str()), "{case}: round trip");
        }
    }
}
