use super::read_shellcheck;
use crate::types::Hit;
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn unparsed_scripts_keep_their_first_error_and_lose_all_hits() {
    let folder = Path::new("/work/project");
    for (name, stdout, hits, unparsed) in [
        (
            "broken string",
            include_str!("fixtures/unparsed_script.json"),
            vec![Hit {
                path: RelPath::new("quote.sh"), line: Some(3), col: Some(6),
                what: "Double quote to prevent globbing and word splitting.".into(),
            }],
            vec![(RelPath::new("broken.sh"), "SC1073 Couldn't parse this double quoted string. Fix to allow more checks.".into())],
        ),
        (
            "unsupported shell",
            r#"{"comments":[
                {"file":"z.sh","line":1,"column":1,"level":"error","code":1071,"message":"Unsupported shell."},
                {"file":"a.sh","line":2,"column":6,"level":"info","code":2086,"message":"Quote this."}
            ]}"#,
            vec![Hit { path: RelPath::new("a.sh"), line: Some(2), col: Some(6), what: "Quote this.".into() }],
            vec![(RelPath::new("z.sh"), "SC1071 Unsupported shell.".into())],
        ),
        (
            "all unparsed",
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
        assert_eq!(read_shellcheck(&out, "SC2086", folder, folder), Ok((hits, unparsed)), "{name}");
    }
}
