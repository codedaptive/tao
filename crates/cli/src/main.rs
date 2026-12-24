use std::io::{self, IsTerminal};

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            cli::cannot_read_cwd(&e, &mut io::stderr().lock());
            std::process::exit(2);
        }
    };
    let clock = host::SystemClock::new();
    let vars = cli::env_vars_of(std::env::vars_os());
    let process = cli::ProcessValues {
        home: cli::home_from(vars.get(engines::HOME_VAR).map(Into::into)),
        vars,
        exe: std::env::current_exe().and_then(std::fs::canonicalize),
        interactive: io::stdin().is_terminal() && io::stderr().is_terminal(),
        clock: &clock,
    };
    let code = cli::run(&args, &cwd, process, &mut io::stdout().lock(), &mut io::stderr().lock());
    std::process::exit(i32::from(code));
}
