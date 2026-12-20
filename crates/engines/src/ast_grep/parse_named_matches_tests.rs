// codechi:test zut
use super::{parse_named_matches, NamedMatch};
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn named_match_stream_cases() {
    let row = concat!(
        r#"{"text":"def die(): pass","range":{"byteOffset":{"start":10,"end":25},"#,
        r#""start":{"line":2,"column":0},"end":{"line":2,"column":15}},"file":"pkg/die.py","#,
        r#""lines":"def die(): pass","charCount":{"leading":0,"trailing":0},"language":"Python","#,
        r#""metaVariables":{"single":{"NAME":{"text":"die","range":{"byteOffset":{"start":14,"end":17},"#,
        r#""start":{"line":2,"column":4},"end":{"line":2,"column":7}}}},"multi":{},"transformed":{}}}"#,
    );
    let named = NamedMatch { path: RelPath::new("die.py"), line: 3, name: "die".into() };
    for (code, stdout, want) in [
        (Some(1), format!("{row}\n\n{row}").into_bytes(), Some(vec![named.clone(), named])),
        (Some(0), row.replace("pkg/", "other/").into_bytes(), Some(vec![])),
        (Some(0), vec![], Some(vec![])),
        (Some(1), vec![], None),
        (None, vec![], None),
        (Some(0), vec![255], None),
        (Some(0), b"oops".to_vec(), None),
        (Some(0), row.replace("NAME", "OTHER").into_bytes(), None),
        (Some(0), row.replace("file", "other").into_bytes(), None),
        (Some(0), row.replace("line", "other").into_bytes(), None),
        (Some(0), row.replace(":2,", ":-1,").into_bytes(), None),
        (Some(0), row.replace(":2,", ":4294967294,").into_bytes(),
            Some(vec![NamedMatch { path: RelPath::new("die.py"), line: 4294967295, name: "die".into() }])),
        (Some(0), row.replace(":2,", ":4294967295,").into_bytes(), None),
        (Some(0), row.replace(":2,", ":4294967296,").into_bytes(), None),
    ] {
        let out = Output { code, stdout, stderr: vec![] };
        let got = parse_named_matches(&out, Path::new("/repo"), Path::new("/repo/pkg"));
        assert_eq!(got.ok(), want, "{code:?} {:?}", out.stdout);
    }
}
