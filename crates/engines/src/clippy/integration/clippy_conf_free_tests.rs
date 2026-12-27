// codechi:test zit
//! ZIT for clippy_conf_free.rs: the real `cargo_root` and the conf-file look-up read a canonical temp workspace the
//! test makes (a root `Cargo.toml` and a `member/` crate) and removes before asserting. The fake host answers
//! `cargo metadata` with hand-built JSON naming the temp member, and panics on any other command.

use crate::clippy::clippy_conf_free;
use crate::host::Host;
use procio::{Cmd, Output, ProcError};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

/// What the fake `cargo metadata` prints.
enum Metadata {
    Member,
    Empty,
    Exit101,
    Unparsable,
}

struct Row {
    name: &'static str,
    /// Folders, relative to the temp root, that hold a `Cargo.toml`.
    manifests: &'static [&'static str],
    /// Conf files to write, relative to the temp root.
    confs: &'static [&'static str],
    metadata: Metadata,
    want: bool,
    /// Whether the host is asked to run anything.
    runs: bool,
}

/// A fresh, canonical temp folder holding an empty file at each of `manifests` and `confs`.
fn tree(name: &str, row: &Row) -> PathBuf {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-clippy-conf-free-{name}", std::process::id()));
    fs::create_dir_all(root.join("member")).unwrap();
    let root = fs::canonicalize(root).unwrap();
    for dir in row.manifests {
        fs::write(root.join(dir).join("Cargo.toml"), "").unwrap();
    }
    for conf in row.confs {
        fs::write(root.join(conf), "").unwrap();
    }
    root
}

fn answer(metadata: &Metadata, root: &Path) -> Output {
    let member = root.join("member/Cargo.toml");
    let (code, stdout, stderr) = match metadata {
        Metadata::Member => (0, format!(r#"{{"packages":[{{"manifest_path":{:?}}}]}}"#, member.display().to_string()), ""),
        Metadata::Empty => (0, r#"{"packages":[]}"#.into(), ""),
        Metadata::Exit101 => (101, String::new(), "error: failed to load manifest\n"),
        Metadata::Unparsable => (0, "not json\n".to_string(), ""),
    };
    Output { code: Some(code), stdout: stdout.into_bytes(), stderr: stderr.as_bytes().to_vec() }
}

fn conf_free(row: &Row) -> (bool, usize) {
    let root = tree(row.name, row);
    let calls = Cell::new(0);
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        calls.set(calls.get() + 1);
        assert_eq!((cmd.program.to_str(), cmd.args.first().and_then(|arg| arg.to_str())), (Some("cargo"), Some("metadata")));
        Ok(answer(&row.metadata, &root))
    };
    let raw_chars = Cell::new(None);
    let host = Host {
        ports: crate::disk_ports::disk_ports(), run: &run, on_path: &|_| true, raw_chars: &raw_chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = clippy_conf_free(&root.join("member"), &host);
    fs::remove_dir_all(&root).unwrap();
    (got, calls.get())
}

#[test]
fn true_only_when_metadata_reads_and_no_package_folder_or_ancestor_holds_a_conf_file() {
    let workspace: &[&str] = &[".", "member"];
    let rows = [
        Row { name: "clean", manifests: workspace, confs: &[], metadata: Metadata::Member, want: true, runs: true },
        Row {
            name: "member-conf",
            manifests: workspace,
            confs: &["member/clippy.toml"],
            metadata: Metadata::Member,
            want: false,
            runs: true,
        },
        Row {
            name: "root-dot-conf",
            manifests: workspace,
            confs: &[".clippy.toml"],
            metadata: Metadata::Member,
            want: false,
            runs: true,
        },
        Row { name: "empty", manifests: workspace, confs: &[], metadata: Metadata::Empty, want: false, runs: true },
        Row { name: "exit-101", manifests: workspace, confs: &[], metadata: Metadata::Exit101, want: false, runs: true },
        Row { name: "unparsable", manifests: workspace, confs: &[], metadata: Metadata::Unparsable, want: false, runs: true },
        Row { name: "no-cargo", manifests: &[], confs: &[], metadata: Metadata::Member, want: false, runs: false },
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let (got, calls) = conf_free(row);
            (got != row.want || (calls > 0) != row.runs)
                .then(|| format!("{}: got {got} with {calls} runs, want {} with runs {}", row.name, row.want, row.runs))
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
