use crate::var_names::{GOMAXPROCS, RAYON_NUM_THREADS};
use crate::worker_env::worker_env;
use crate::EnvVars;
use ports::Cmd;
use rules::Engine;

pub(crate) fn worker_runtime(base: &mut Cmd, vars: &EnvVars, engine: Engine, jobs: usize) {
    let names: &[&str] = match engine {
        Engine::Clippy | Engine::Ripgrep | Engine::AstGrep | Engine::Ruff | Engine::CargoAudit | Engine::Ting => {
            &[RAYON_NUM_THREADS]
        }
        Engine::GolangciLint | Engine::Gitleaks | Engine::Actionlint | Engine::Vale => &[GOMAXPROCS],
        _ => &[],
    };
    for name in names {
        worker_env(base, vars, name, jobs);
    }
}
