use crate::ports_of;

pub fn real_ports() -> engines::EnginePorts<'static> {
    ports_of(
        engines::EnvVars(std::env::vars_os().collect()),
        super::real_clock::real_clock(),
        Box::leak(Box::new(repo_git::GitRepo::default())),
    )
}
