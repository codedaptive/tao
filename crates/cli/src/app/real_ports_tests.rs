use super::real_ports::real_ports;

#[test]
fn real_ports_share_the_repo_and_capture_the_search_path() {
    let ports = real_ports();
    assert!(std::ptr::addr_eq(ports.repo, real_ports().repo));
    assert_eq!(ports.env.path, std::env::var_os("PATH"));
    #[cfg(not(windows))]
    assert_eq!(ports.env.pathext, None);
}

#[test]
fn each_command_gets_its_own_memo() {
    assert!(!std::ptr::eq(real_ports().memo, real_ports().memo));
}
