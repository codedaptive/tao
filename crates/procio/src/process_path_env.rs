use ports::PathEnv;
use std::env::var_os;

pub(crate) fn process_path_env() -> PathEnv {
    PathEnv {
        path: var_os("PATH"),
        #[cfg(windows)]
        pathext: var_os("PATHEXT"),
        #[cfg(not(windows))]
        pathext: None,
    }
}
