// codechi:test zut
use super::ports_of::ports_of;
use engines::EnvVars;
use std::ffi::OsString;
use std::ptr;

#[test]
fn ports_of_uses_the_supplied_environment_per_command() {
    let vars = EnvVars(vec![
        ("HOME".into(), "/h".into()),
        ("PATH".into(), "/tao/literal/bin".into()),
        ("PATHEXT".into(), ".TAO".into()),
        ("CCTAO_JOBS".into(), "4".into()),
    ]);
    let clock = ports_fakes::FakeClock::new(0);
    let git = repo_git::GitRepo::default();
    let ports = ports_of(vars.clone(), &clock, &git);
    let empty = ports_of(EnvVars::default(), &clock, &git);
    for defaults in [ports, empty] {
        assert_eq!(defaults.jobs, None);
        assert!(defaults.worker_runs.is_none());
    }
    assert_eq!(ports.vars, &vars);
    assert_eq!(ports.env.path, Some(OsString::from("/tao/literal/bin")));
    assert_eq!(ports.env.pathext, cfg!(windows).then(|| OsString::from(".TAO")));
    assert_eq!(empty.env.path, None);
    assert!(ptr::addr_eq(ports.repo, &git));
    assert!(ptr::addr_eq(empty.repo, &git));
    assert!(!ptr::eq(ports.memo, empty.memo));
    assert!(!ptr::eq(ports.vars, empty.vars));
}
