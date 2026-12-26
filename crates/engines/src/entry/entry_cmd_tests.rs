// codechi:test zut
use super::{entry_cmd, run_plain, Entry, Narrow, Params, Pick, RuleConfig};
use procio::Output;
use rules::Engine;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(super) fn fake_entry(pick: Pick, params: Params, config: Option<&'static str>) -> Entry {
    Entry {
        name: "lint",
        engine: Engine::Clippy,
        program: "lint",
        needs: &["lint"],
        never: None,
        args: &["check"],
        pick,
        params,
        config,
        rule_config: RuleConfig::Taken,
        after: &["."],
        narrow: Narrow::Cannot,
        version: None,
        lines: &[],
        since: &[],
        refuse: |_| None,
        rule_alias: super::no_alias,
        unknown: |_: &Output, _: &str| None,
        read: |_, _, _, _| Ok(Vec::new()),
        run: run_plain,
    }
}

fn argv(entry: &Entry, pick: &str, params: &[&str], config: Option<&str>) -> Vec<OsString> {
    let params: Vec<OsString> = params.iter().map(OsString::from).collect();
    let cmd = entry_cmd(entry, pick.as_ref(), &params, config, Path::new("/no/such/folder"), crate::fake_ports::fake_ports());
    assert_eq!(cmd.program, OsString::from("lint"));
    assert_eq!(cmd.cwd, Some(PathBuf::from("/no/such/folder")));
    cmd.args
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn an_arg_pick_joins_the_check_to_its_flag_between_the_fixed_args_then_params_config_and_after() {
    let entry = fake_entry(Pick::Arg("--select="), Params::Args(&[]), Some("--config="));
    let got = argv(&entry, "E711", &["--allow=E1", "--allow=E2"], Some("ruff.toml"));
    assert_eq!(got, os(&["check", "--select=E711", "--allow=E1", "--allow=E2", "--config=ruff.toml", "."]));
}

#[test]
fn a_check_beginning_with_a_dash_stays_one_argument_with_its_flag() {
    let entry = fake_entry(Pick::Arg("--select="), Params::Args(&[]), None);
    assert_eq!(argv(&entry, "--fix", &[], None), os(&["check", "--select=--fix", "."]));
}

#[test]
fn no_config_given_adds_no_config_argument() {
    let entry = fake_entry(Pick::Arg("--select="), Params::Args(&[]), Some("--config="));
    assert_eq!(argv(&entry, "E711", &[], None), os(&["check", "--select=E711", "."]));
}

#[test]
fn an_entry_without_a_config_flag_drops_the_rules_config() {
    let entry = fake_entry(Pick::Arg("--select="), Params::Args(&[]), None);
    assert_eq!(argv(&entry, "E711", &[], Some("ruff.toml")), os(&["check", "--select=E711", "."]));
}

#[test]
fn a_file_pick_passes_the_option_then_the_path_as_two_arguments() {
    let entry = fake_entry(Pick::File("--rule"), Params::Template, None);
    let got = argv(&entry, "/tmp/cctao-ast-grep-1-0.yml", &[], None);
    assert_eq!(got, os(&["check", "--rule", "/tmp/cctao-ast-grep-1-0.yml", "."]));
}

#[test]
fn a_none_pick_passes_no_check() {
    let entry = fake_entry(Pick::None, Params::Args(&[]), None);
    assert_eq!(argv(&entry, "slop", &[], None), os(&["check", "."]));
}

#[test]
fn entry_cmd_local_eslint() {
    let folder = std::path::Path::new(crate::fake_top::FAKE_TOP);
    let local = folder.join("node_modules").join(".bin").join(if cfg!(windows) { "eslint.CMD" } else { "eslint" });
    let processes = ports_fakes::FakeProcesses::new().with_program(&local, |_| unreachable!());
    let ports = crate::EnginePorts { processes: &processes, ..crate::fake_ports::fake_ports() };
    let cmd = entry_cmd(&crate::eslint::ESLINT, "".as_ref(), &[], None, folder, ports);
    assert_eq!(cmd.program, local.as_os_str());
    assert_eq!(cmd.cwd.as_deref(), Some(folder));
}
