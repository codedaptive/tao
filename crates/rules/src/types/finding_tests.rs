// codechi:test zut

use super::{Engine, Finding, Kind, RelPath, Severity};

fn finding(kind: Kind, owner: Option<&str>, col: Option<u32>) -> Finding {
    Finding {
        rule: "no-bool".to_string(),
        engine: Engine::AstGrep,
        kind,
        severity: Severity::Warning,
        owner: owner.map(str::to_string),
        path: RelPath::new("src/a.rs"),
        line: Some(7),
        col,
        what: "stored Bool".to_string(),
        fix: "Store a bitmap field.".to_string(),
        library: None,
        sample: None,
    }
}

#[test]
fn serializes_every_field_by_name() {
    let text = toml::to_string(&finding(Kind::Security, Some("core"), Some(3))).unwrap();
    let expected = "rule = \"no-bool\"\nengine = \"ast-grep\"\nkind = \"security\"\nseverity = \"warning\"\n\
                    owner = \"core\"\npath = \"src/a.rs\"\nline = 7\ncol = 3\nwhat = \"stored Bool\"\n\
                    fix = \"Store a bitmap field.\"\n";
    assert_eq!(text, expected);
}

#[test]
fn owner_is_left_out_when_none() {
    let text = toml::to_string(&finding(Kind::Quality, None, Some(3))).unwrap();
    assert!(!text.contains("owner"), "{text}");
    assert!(text.contains("severity = \"warning\"\npath = \"src/a.rs\"\n"), "{text}");
}

#[test]
fn col_is_left_out_when_none() {
    let text = toml::to_string(&finding(Kind::Quality, None, None)).unwrap();
    assert!(!text.contains("col"), "{text}");
    assert!(text.contains("line = 7\n"), "{text}");
}

#[test]
fn optional_line_round_trips_through_toml() {
    for (line, line_in_text) in [(Some(7), true), (None, false)] {
        let mut original = finding(Kind::Quality, None, None);
        original.line = line;
        let text = toml::to_string(&original).unwrap();
        assert_eq!(text.contains("line = "), line_in_text, "{text}");
        let read: Finding = toml::from_str(&text).unwrap();
        assert_eq!(read, original, "{text}");
    }
}

#[test]
fn reads_back_without_owner_or_col() {
    let text = "rule = \"r\"\nengine = \"swiftlint\"\nkind = \"quality\"\nseverity = \"error\"\npath = \"a.swift\"\n\
                line = 2\nwhat = \"w\"\nfix = \"f\"\n";
    let read: Finding = toml::from_str(text).unwrap();
    assert_eq!(read.engine, Engine::SwiftLint);
    assert_eq!(read.kind, Kind::Quality);
    assert_eq!(read.severity, Severity::Error);
    assert_eq!(read.owner, None);
    assert_eq!(read.col, None);
}

#[test]
fn reads_back_a_security_finding_with_its_owner() {
    for name in ["tessera", "ting"] {
        let text = format!(
            "rule = \"r\"\nengine = \"{name}\"\nkind = \"security\"\nseverity = \"error\"\nowner = \"web\"\n\
             path = \"a.rs\"\nline = 2\nwhat = \"w\"\nfix = \"f\"\n"
        );
        let read: Finding = toml::from_str(&text).unwrap();
        assert_eq!(read.engine, Engine::Tessera, "{name}");
        assert_eq!(read.kind, Kind::Security, "{name}");
        assert_eq!(read.owner.as_deref(), Some("web"), "{name}");
    }
}

#[test]
fn library_and_sample_in_json_and_toml() {
    for (library, sample, expected) in [
        (Some("BitmapKit"), Some("Sources/Core/Order.swift"), r#"{"rule":"no-bool","engine":"ast-grep","kind":"quality","severity":"warning","path":"src/a.rs","line":7,"what":"stored Bool","fix":"Store a bitmap field.","library":"BitmapKit","sample":"Sources/Core/Order.swift"}"#),
        (None, None, r#"{"rule":"no-bool","engine":"ast-grep","kind":"quality","severity":"warning","path":"src/a.rs","line":7,"what":"stored Bool","fix":"Store a bitmap field.","library":null,"sample":null}"#),
    ] {
        let mut hit = finding(Kind::Quality, None, None);
        hit.library = library.map(str::to_string);
        hit.sample = sample.map(str::to_string);
        let json = super::test_json::to_json(&hit);
        assert_eq!(json, expected, "{json}");
        let text = toml::to_string(&hit).unwrap();
        if library.is_none() {
            assert!(!text.contains("library") && !text.contains("sample"), "{text}");
        }
        assert_eq!(toml::from_str::<Finding>(&text).unwrap(), hit, "{text}");
    }
}
