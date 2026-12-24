// codechi:test zut
use super::read_shellcheck;
use crate::types::Hit;
use ports::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn unparsed_scripts_keep_their_first_error_and_only_matching_parser_hits() {
    let folder = Path::new("/work/project");
    for (name, check, stdout, hits, unparsed) in [
        (
            "broken string", "SC2086",
            include_str!("fixtures/unparsed_script.json"),
            vec![Hit {
                path: RelPath::new("quote.sh"), line: Some(3), col: Some(6),
                what: "Double quote to prevent globbing and word splitting.".into(),
            }],
            vec![(RelPath::new("broken.sh"), "SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into())],
        ),
        (
            "nonmatching parser check", "SC1090",
            include_str!("fixtures/unparsed_script.json"),
            vec![],
            vec![(RelPath::new("broken.sh"), "SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into())],
        ),
        (
            "parse-family warning on an unparsed file is dropped", "SC1090",
            r#"{"comments":[
                {"file":"broken.sh","line":3,"column":8,"level":"error","code":1073,"message":"Couldn't parse this."},
                {"file":"broken.sh","line":5,"column":1,"level":"warning","code":1090,"message":"Can't follow non-constant source."}
            ]}"#,
            vec![],
            vec![(RelPath::new("broken.sh"), "SC1073 Couldn't parse this.".into())],
        ),
        (
            "matching parser check", "SC1073",
            include_str!("fixtures/unparsed_script.json"),
            vec![Hit {
                path: RelPath::new("broken.sh"), line: Some(3), col: Some(8),
                what: "Couldn't parse this double quoted string. Fix to allow more checks.".into(),
            }],
            vec![(RelPath::new("broken.sh"), "SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into())],
        ),
        (
            "outside parse failure", "SC1072",
            r#"{"comments":[
                {"file":"/work/other/bad.sh","line":2,"column":1,"level":"error","code":1072,"message":"Missing quote."}
            ]}"#,
            vec![],
            vec![],
        ),
        (
            "unsupported shell", "SC2086",
            r#"{"comments":[
                {"file":"z.sh","line":1,"column":1,"level":"error","code":1071,"message":"Unsupported shell."},
                {"file":"a.sh","line":2,"column":6,"level":"info","code":2086,"message":"Quote this."}
            ]}"#,
            vec![Hit { path: RelPath::new("a.sh"), line: Some(2), col: Some(6), what: "Quote this.".into() }],
            vec![(RelPath::new("z.sh"), "SC1071 Unsupported shell.".into())],
        ),
        (
            "all unparsed", "SC2086",
            r#"{"comments":[
                {"file":"a.sh","line":2,"column":6,"level":"info","code":2086,"message":"Quote this."},
                {"file":"z.sh","line":1,"column":1,"level":"error","code":1071,"message":"Unsupported shell."},
                {"file":"a.sh","line":3,"column":2,"level":"error","code":1072,"message":"Missing quote."}
            ]}"#,
            vec![],
            vec![
                (RelPath::new("z.sh"), "SC1071 Unsupported shell.".into()),
                (RelPath::new("a.sh"), "SC1072 Missing quote.".into()),
            ],
        ),
    ] {
        let out = Output { code: Some(1), stdout: stdout.as_bytes().to_vec(), stderr: vec![] };
        assert_eq!(read_shellcheck(&out, check, folder, folder), Ok((hits, unparsed)), "{name}");
    }
}
