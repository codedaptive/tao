// codechi:test zut
use crate::layer_judge::layer_judge;

#[test]
fn layer_judge_judges_rows() {
    let allowed = r#"{"packages":[
        {"name":"app","metadata":{"tao":{"kind":"logic"}},"dependencies":[{"name":"parse","kind":null}]},
        {"name":"parse","metadata":{"tao":{"kind":"pure"}},"dependencies":[]}
    ]}"#;
    let breach = r#"{"packages":[
        {"name":"app","metadata":{"tao":{"kind":"logic"}},"dependencies":[{"name":"disk","kind":null}]},
        {"name":"disk","metadata":{"tao":{"kind":"implementation"}},"dependencies":[]}
    ]}"#;
    let rows = [
        ("allowed", allowed, vec![], vec![]),
        (
            "breach",
            breach,
            vec![],
            vec!["app (logic) may not depend on disk (implementation)"],
        ),
        ("allowlisted", breach, vec![("app", "disk")], vec![]),
        (
            "now allowed",
            allowed,
            vec![("app", "parse")],
            vec!["allowlist row app -> parse is no longer a breach; remove it"],
        ),
        (
            "missing kind",
            r#"{"packages":[{"name":"app","metadata":null,"dependencies":[]}]}"#,
            vec![],
            vec!["app states no kind in [package.metadata.tao]"],
        ),
        (
            "out of scope",
            r#"{"packages":[
                {"name":"app","metadata":{"tao":{"kind":"logic"}},"dependencies":[
                    {"name":"disk","kind":"dev"},{"name":"ccvcslib","kind":"build"},{"name":"regex","kind":null}
                ]},
                {"name":"disk","metadata":{"tao":{"kind":"implementation"}},"dependencies":[]}
            ]}"#,
            vec![],
            vec![],
        ),
        (
            "external implementation",
            r#"{"packages":[{"name":"app","metadata":{"tao":{"kind":"logic"}},
                "dependencies":[{"name":"ccvcslib","kind":null}]}]}"#,
            vec![],
            vec!["app (logic) may not depend on ccvcslib (implementation)"],
        ),
        (
            "implementation adapts ccvcslib",
            r#"{"packages":[{"name":"repo-git","metadata":{"tao":{"kind":"implementation"}},
                "dependencies":[{"name":"ccvcslib","kind":null}]}]}"#,
            vec![],
            vec![],
        ),
        (
            "implementation on workspace implementation",
            r#"{"packages":[
                {"name":"repo-git","metadata":{"tao":{"kind":"implementation"}},
                    "dependencies":[{"name":"procio","kind":null}]},
                {"name":"procio","metadata":{"tao":{"kind":"implementation"}},"dependencies":[]}
            ]}"#,
            vec![],
            vec!["repo-git (implementation) may not depend on procio (implementation)"],
        ),
    ];
    for (case, json, allowlist, expected) in rows {
        assert_eq!(layer_judge(json, &allowlist), expected, "{case}");
    }
}
