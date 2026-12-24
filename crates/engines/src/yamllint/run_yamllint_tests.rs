// codechi:test zut
use super::{run_yamllint, YAMLLINT};
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::not_unicode_path::not_unicode_path;
use crate::types::Stop;
use crate::EnginePorts;
use ports::Oid;
use ports_fakes::{FakeFiles, FakeRepo};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_yamllint_rejects_non_unicode_base() {
    let folder = Path::new(FAKE_TOP).join(not_unicode_path("bad", ""));
    let repo = FakeRepo::new().with_copy(folder.clone(), Oid("head".into()), vec![], vec!["a.yaml".into()], vec![], vec![]);
    let files = FakeFiles::new().with_file(folder.join("a.yaml"), "").with_file(folder.join(".yamllint"), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let rule = Rule::new("yaml", Engine::Yamllint, "truthy");
        let result = run_yamllint(&YAMLLINT, &rule, &folder, host);
        assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
            if stderr.contains(".yamllint") && stderr.contains("UTF-8")), "{result:?}");
    });
}
