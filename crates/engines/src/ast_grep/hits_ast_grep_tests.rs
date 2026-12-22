// codechi:test zut
use super::{hits_ast_grep, AST_GREP};
use crate::host::Host;
use crate::types::Stop;
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn embedded_mode_errors_precede_io() {
    let folder = Path::new(".");
    let host = Host {
        ports: crate::fake_ports::fake_ports(),
        run: &|_| panic!("unexpected run"),
        on_path: &|_| panic!("unexpected lookup"),
        raw_chars: &Cell::new(None),
        skipped: &Default::default(),
        base: None,
        only: &[],
    };
    let text = "version = 1\n[[rule]]\nid = 'a'\nengine = 'ast-grep'\ncheck = 'r.yml'\nfix = 'f'";
    for (params, why) in [
        ("resolve = 3", "param resolve in r.yml: not a string naming Ting's config"),
        ("resolve = 'cfg'", "unknown param {{resolve}} in r.yml"),
        ("count = 'lines'", "param count in r.yml: takes only \"setup-vs-tests\""),
    ] {
        let mut file = RuleFile::parse(&format!("{text}\nparams = {{ {params} }}"), folder).unwrap();
        file.rules[0].embedded_text = Some("id: {{resolve}}");
        assert_eq!(hits_ast_grep(&AST_GREP, &file.rules[0], folder, &host),
            Err(Stop::Failed { code: None, stderr: why.into() }), "{params}");
    }
}
