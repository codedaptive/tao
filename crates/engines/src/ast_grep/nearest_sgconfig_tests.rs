// codechi:test zut
use super::nearest_sgconfig;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn nearest_sgconfig_cases() {
    let rules = "/w/rules";
    let yml = "w/rules/sgconfig.yml";
    let yaml = "w/rules/sgconfig.yaml";
    let root = if cfg!(windows) { Path::new(r"C:\") } else { Path::new("/") };
    for (label, files, folder, expected) in [
        ("absent", FakeFiles::new().with_folder(rules), rules, None),
        ("yml", FakeFiles::new().with_file(yml, ""), rules, Some("/w/rules/sgconfig.yml")),
        ("yaml", FakeFiles::new().with_file(yaml, ""), rules, Some("/w/rules/sgconfig.yaml")),
        ("root", FakeFiles::new().with_folder("w/repo/rules").with_file("sgconfig.yml", ""),
            "/w/repo/rules", Some("/sgconfig.yml")),
        ("extension order", FakeFiles::new().with_file(yml, "").with_file(yaml, ""),
            rules, Some("/w/rules/sgconfig.yml")),
        ("nearest", FakeFiles::new().with_file(yaml, "").with_file("w/sgconfig.yml", ""),
            rules, Some("/w/rules/sgconfig.yaml")),
        ("link", FakeFiles::new().with_link(yml, "missing"), rules, Some("/w/rules/sgconfig.yml")),
        ("unreadable", FakeFiles::new().with_unreadable_folder("w").with_folder(rules),
            rules, Some("/w/rules/sgconfig.yml")),
        ("resolved", FakeFiles::new().with_folder("w/real/rules").with_file("w/real/sgconfig.yml", "")
            .with_link("w/rules", "real/rules"), rules, Some("/w/real/sgconfig.yml")),
    ] {
        let want: Option<PathBuf> = expected.map(|path| root.join(path));
        assert_eq!(nearest_sgconfig(&root.join(folder), &files), want, "{label}");
    }
}
