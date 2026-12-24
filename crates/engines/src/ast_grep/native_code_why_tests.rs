// codechi:test zut
use super::native_code_why;

#[test]
fn native_code_why_cases() {
    let declared = Some("sgconfig.yml declares customLanguages, which can load native code; cctao does not run ast-grep there");
    for (text, expected) in [
        ("ruleDirs: []\ncustomLanguages:\n  example:\n    libraryPath: example.so\n", declared),
        ("customLanguages: {}", declared),
        ("customLanguages: ~", declared),
        (r#""customLanguages": {}"#, declared),
        (r#""\x63ustomLanguages": {}"#, declared),
        ("ruleDirs: {customLanguages: 1}", None),
        ("CustomLanguages: {}", None),
        ("ruleDirs: [rules]", None),
        ("", None),
        ("a: 1\n---\nb: 2\n", Some("cannot read sgconfig.yml: line 2: a second YAML document; cctao does not run ast-grep there")),
        ("a: 1\na: 2\n", Some("cannot read sgconfig.yml: line 2: duplicate mapping key `a`; cctao does not run ast-grep there")),
    ] {
        assert_eq!(native_code_why("sgconfig.yml", text).as_deref(), expected, "{text:?}");
    }
}
