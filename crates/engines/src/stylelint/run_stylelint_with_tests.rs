// codechi:test zut
use super::{run_stylelint_with, STYLELINT};
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use ports::{Cmd, Output};
use rules::{Engine, RelPath, Rule};
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn run_stylelint_with_batches_in_order() {
    let label = "two 17,000-character stems exceed 32,767 together";
    let names = ["z", "b"].map(|prefix| format!("{prefix}{}.css", "a".repeat(17_000)));
    let checks = Cell::new(0);
    let probes = Cell::new(0);
    let run = |cmd: &Cmd| {
        if cmd.args[0] == "--print-config" {
            probes.set(probes.get() + 1);
            return Ok(Output { code: Some(0), stdout: include_bytes!("fixtures/print_config_rules.json").to_vec(), stderr: vec![] });
        }
        let i = checks.get();
        checks.set(i + 1);
        let tail = &cmd.args[cmd.args.len() - 2..];
        assert!(tail[0].to_string_lossy().starts_with("--suppress-location="), "{label}");
        assert_eq!(tail[1].to_string_lossy(), format!("./{}", names[i]), "{label}");
        let report = serde_json::json!([{"source": names[i], "warnings": [{"rule":"color-no-invalid-hex", "text":"bad hex"}]}]);
        Ok(Output { code: Some(2), stdout: vec![], stderr: report.to_string().into_bytes() })
    };
    let host = Host {
        ports: fake_ports(), run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Cell::new(vec![]), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let rule = Rule::new("css", Engine::Stylelint, "color-no-invalid-hex");
    let sources = |_: &Path| Ok(names.iter().map(PathBuf::from).collect());
    let hits = run_stylelint_with(&sources, &STYLELINT, &rule, Path::new(FAKE_TOP), &host).expect(label);
    assert_eq!((probes.get(), checks.get()), (2, 2), "{label}");
    assert_eq!(hits.into_iter().map(|hit| hit.path).collect::<Vec<_>>(), names.each_ref().map(|name| RelPath::new(name)), "{label}");
}
