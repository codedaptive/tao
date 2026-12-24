// codechi:test zut
use super::sgconfig_refusal;
use crate::types::Stop;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn sgconfig_refusal_cases() {
    let rules = if cfg!(windows) { r"C:\w\rules" } else { "/w/rules" };
    let yml = "w/rules/sgconfig.yml";
    let clean = "ruleDirs: []";
    for (label, files, expected) in [
        ("absent", FakeFiles::new().with_folder(rules), Ok(())),
        ("declares", FakeFiles::new().with_file(yml, "customLanguages: {}"),
            Err("/w/rules/sgconfig.yml declares customLanguages, which can load native code; cctao does not run ast-grep there")),
        ("clean", FakeFiles::new().with_file(yml, clean), Ok(())),
        ("link", FakeFiles::new().with_file("w/rules/target", clean).with_link(yml, "target"),
            Err("cannot read /w/rules/sgconfig.yml: a link, not followed; cctao does not run ast-grep there")),
        ("unreadable", FakeFiles::new().with_unreadable_folder("w").with_folder(rules),
            Err("cannot read /w/rules/sgconfig.yml: cannot open folder /w; cctao does not run ast-grep there")),
        ("encoding", FakeFiles::new().with_file(yml, [0xff]),
            Err("cannot read /w/rules/sgconfig.yml: not UTF-8 text; cctao does not run ast-grep there")),
    ] {
        let expected = expected.map_err(|why| {
            #[cfg(windows)]
            let why = why.replace("/w", "C:/w").replace('/', "\\");
            Stop::Failed { code: None, stderr: why.into() }
        });
        assert_eq!(sgconfig_refusal(Path::new(rules), &files), expected, "{label}");
    }
}
