use crate::entry::{Entry, Pick};
use ports::Cmd;
use rules::Engine;

pub(crate) fn pick_at(entry: &Entry, check: &str, cmd: &Cmd) -> Option<usize> {
    match entry.pick {
        Pick::Arg(_) | Pick::ArgBut { .. } => {
            let picked = format!("{}{check}", entry.pick.flag(check)?);
            let extended = format!("--extend-select={check}");
            let ruff = entry.engine == Engine::Ruff;
            cmd.args.iter().position(|arg| arg == picked.as_str() || (ruff && arg == extended.as_str()))
        }
        Pick::File(option) => {
            cmd.args.iter().position(|arg| arg == option).map(|at| at + 1).filter(|after| *after < cmd.args.len())
        }
        Pick::None => None,
    }
}
