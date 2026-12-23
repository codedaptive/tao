use crate::ports_of;

pub fn real_clock() -> &'static host::SystemClock {
    Box::leak(Box::new(host::SystemClock::new()))
}

pub fn real_ports() -> engines::EnginePorts<'static> {
    ports_of(engines::EnvVars(std::env::vars_os().collect()), real_clock())
}
