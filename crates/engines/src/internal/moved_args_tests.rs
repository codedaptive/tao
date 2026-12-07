//! Unit tests for moved_args.rs: path-valued flags, absolute paths and the source moved under the copy; the rest kept.

use crate::moved_args::moved_args;
use std::path::{Path, PathBuf};

#[test]
fn paths_under_the_head_are_moved_and_the_rest_kept() {
    let cases: [(&[&str], &[&str]); 16] = [
        (&["-I../inc"], &["-I/c/copy/inc"]),
        (&["-I", "../inc"], &["-I", "/c/copy/inc"]),
        (&["-isystem/h/top/sys"], &["-isystem/c/copy/sys"]),
        (&["-isysroot/h/top/sdk"], &["-isysroot/c/copy/sdk"]),
        (&["-iquote../q"], &["-iquote/c/copy/q"]),
        (&["-include-pch/h/top/p.pch"], &["-include-pch/c/copy/p.pch"]),
        (&["--sysroot=/h/top/sdk"], &["--sysroot=/c/copy/sdk"]),
        (&["--sysroot", "/h/top/sdk"], &["--sysroot", "/c/copy/sdk"]),
        (&["-ivfsoverlay", "v.yaml"], &["-ivfsoverlay", "/c/copy/build/v.yaml"]),
        (&["/h/top/lib/x.a"], &["/c/copy/lib/x.a"]),
        (&["/usr/lib/x.a"], &["/usr/lib/x.a"]),
        (&["clang", "-x", "c", "-c", "-DX=1", "-std=c11"], &["clang", "-x", "c", "-c", "-DX=1", "-std=c11"]),
        (&["../src/a.c", "out.o"], &["/c/copy/src/a.c", "out.o"]),
        (&["-o", "out.o"], &["-o", "/c/copy/build/out.o"]),
        (&["-I/usr/include"], &["-I/usr/include"]),
        (&["-c", "-I"], &["-c", "-I"]),
    ];
    let heads = [PathBuf::from("/h/top")];
    for (args, want) in cases {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let got = moved_args(&args, Path::new("/h/top/build"), &heads, Path::new("/c/copy"), Some("../src/a.c"));
        assert_eq!(got, want, "{args:?}");
    }
}
