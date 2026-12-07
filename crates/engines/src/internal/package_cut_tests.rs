//! ZUT for package_cut.rs: listings, checked files and paths written by hand; nothing is read from disk.

use crate::package_cut::package_cut;
use rules::{Engine, RelPath};

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn package_cut_cases() {
    // A Cargo workspace: a virtual root, members one and two, and nested inside one a package of its own.
    let cargo_listing = paths(&[
        "Cargo.toml",
        "one/Cargo.toml",
        "one/src/lib.rs",
        "one/src/other.rs",
        "one/inner/Cargo.toml",
        "one/inner/src/lib.rs",
        "two/Cargo.toml",
        "two/src/lib.rs",
        "build.rs",
    ]);
    let rust = paths(&["build.rs", "one/inner/src/lib.rs", "one/src/lib.rs", "one/src/other.rs", "two/src/lib.rs"]);
    // A crate whose Cargo.toml lies above the rule file's folder, so none is listed.
    let no_manifest = paths(&["src/lib.rs", "src/other.rs"]);
    let go_listing = paths(&["go.mod", "top.go", "one/main.go", "one/other.go", "one/deep/deep.go", "two/main.go"]);
    let go = paths(&["go.mod", "one/deep/deep.go", "one/main.go", "one/other.go", "top.go", "two/main.go"]);
    let python = paths(&["py/a.py", "py/b.py", "other/c.py"]);
    // (case, engine, listing, checked files, only, expected)
    let rows: [(&str, Engine, &[RelPath], &[RelPath], &[&str], &[&str]); 13] = [
        ("clippy: no only keeps every file", Engine::Clippy, &cargo_listing, &rust, &[], &[
            "build.rs",
            "one/inner/src/lib.rs",
            "one/src/lib.rs",
            "one/src/other.rs",
            "two/src/lib.rs",
        ]),
        ("clippy: a file gives its whole package", Engine::Clippy, &cargo_listing, &rust, &["one/src/lib.rs"], &[
            "one/src/lib.rs",
            "one/src/other.rs",
        ]),
        ("clippy: a nested package is a package of its own", Engine::Clippy, &cargo_listing, &rust, &["one/inner/src/lib.rs"], &[
            "one/inner/src/lib.rs",
        ]),
        ("clippy: a folder gives every package under it", Engine::Clippy, &cargo_listing, &rust, &["one"], &[
            "one/inner/src/lib.rs",
            "one/src/lib.rs",
            "one/src/other.rs",
        ]),
        ("clippy: two packages", Engine::Clippy, &cargo_listing, &rust, &["two/src/lib.rs", "one/src/other.rs"], &[
            "one/src/lib.rs",
            "one/src/other.rs",
            "two/src/lib.rs",
        ]),
        ("clippy: a file under the root manifest", Engine::Clippy, &cargo_listing, &rust, &["build.rs"], &["build.rs"]),
        ("clippy: no manifest listed is one package", Engine::Clippy, &no_manifest, &no_manifest, &["src/lib.rs"], &[
            "src/lib.rs",
            "src/other.rs",
        ]),
        ("golangci-lint: a file gives its folder, not the folders below", Engine::GolangciLint, &go_listing, &go, &["one/main.go"], &[
            "one/main.go",
            "one/other.go",
        ]),
        ("golangci-lint: a file at the top gives the top folder", Engine::GolangciLint, &go_listing, &go, &["top.go"], &["go.mod", "top.go"]),
        ("golangci-lint: a folder gives everything under it", Engine::GolangciLint, &go_listing, &go, &["one"], &[
            "one/deep/deep.go",
            "one/main.go",
            "one/other.go",
        ]),
        ("golangci-lint: nothing under the paths", Engine::GolangciLint, &go_listing, &go, &["three"], &[]),
        ("ruff: only the files under the paths", Engine::Ruff, &python, &python, &["py/a.py"], &["py/a.py"]),
        ("ruff: a folder", Engine::Ruff, &python, &python, &["py"], &["py/a.py", "py/b.py"]),
    ];
    for (case, engine, listing, files, only, expected) in rows {
        assert_eq!(package_cut(engine, listing, files.to_vec(), &paths(only)), paths(expected), "{case}");
    }
}
