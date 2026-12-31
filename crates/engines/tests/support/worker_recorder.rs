use std::env;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

fn receipt(path: &Path, fields: &[String]) {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path).unwrap();
    for field in fields {
        for byte in field.as_bytes() { write!(file, "{byte:02x}").unwrap(); }
        writeln!(file).unwrap();
    }
}

fn main() {
    let exe = fs::canonicalize(env::current_exe().unwrap()).unwrap();
    let cwd = fs::canonicalize(env::current_dir().unwrap()).unwrap();
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--fixture-worker") {
        let index = &args[1];
        receipt(&exe.with_extension(format!("worker-{index}")), &[
            exe.display().to_string(), cwd.display().to_string(), std::process::id().to_string(), index.clone(),
        ]);
        std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
        return;
    }
    let kind = if args.iter().any(|arg| arg == "--version") { "version" }
        else if args.iter().any(|arg| arg == "--help") { "help" } else { "check" };
    let mut fields = vec![exe.display().to_string(), cwd.display().to_string()];
    for name in ["MYPY_NUM_WORKERS", "PYLINTRC", "PYTHONPATH", "RAYON_NUM_THREADS", "GOMAXPROCS"] {
        fields.push(env::var(name).unwrap_or_else(|_| "<unset>".into()));
    }
    fields.extend(args.iter().cloned());
    receipt(&exe.with_extension(kind), &fields);
    if kind == "version" {
        if exe.file_stem().unwrap().to_string_lossy().eq_ignore_ascii_case("pylint") {
            println!("pylint 4.1.4");
        } else { println!("mypy 2.4.1"); }
        return;
    }
    if kind == "help" { println!("--jobs N --num-workers N"); return; }
    let count = args.windows(2).find(|pair| pair[0] == "--jobs" || pair[0] == "--num-workers")
        .map(|pair| pair[1].parse::<usize>().unwrap())
        .or_else(|| env::var("MYPY_NUM_WORKERS").ok().map(|value| value.parse().unwrap())).unwrap_or(1);
    let mut workers: Vec<_> = (0..count).map(|index| Command::new(&exe)
        .args(["--fixture-worker", &index.to_string()]).stdin(Stdio::piped()).stdout(Stdio::null())
        .stderr(Stdio::null()).spawn().unwrap()).collect();
    for worker in &mut workers { drop(worker.stdin.take()); }
    for worker in &mut workers { assert!(worker.wait().unwrap().success()); }
    if exe.file_stem().unwrap().to_string_lossy().eq_ignore_ascii_case("pylint") {
        println!("{{\"messages\":[]}}");
    }
}
