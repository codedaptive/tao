use super::ports_of::ports_of;

pub(crate) fn real_ports() -> engines::EnginePorts<'static> {
    ports_of(engines::EnvVars(std::env::vars_os().collect()))
}
