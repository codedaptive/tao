use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ports::{Cmd, Output, PathEnv, ProcError, Processes};

struct Isolated {
    inner: &'static dyn Processes,
    target: PathBuf,
}

impl Processes for Isolated {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        let mut cmd = cmd.clone();
        cmd.env.push(("CARGO_TARGET_DIR".into(), self.target.as_os_str().to_owned()));
        cmd.env.push(("CARGO_NET_OFFLINE".into(), "true".into()));
        self.inner.run(&cmd, env)
    }

    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        self.inner.which(program, env)
    }

    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        self.inner.which_in_dir(dir, name, env)
    }
}

pub(crate) fn cargo_isolated(ports: engines::EnginePorts<'static>, folder: &Path) -> engines::EnginePorts<'static> {
    engines::EnginePorts {
        processes: Box::leak(Box::new(Isolated { inner: ports.processes, target: folder.join("target") })),
        ..ports
    }
}
