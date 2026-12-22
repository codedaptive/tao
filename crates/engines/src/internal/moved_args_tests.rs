// codechi:test zut
//! Unit tests for moved_args.rs: path-valued flags (MSVC slash flags only when `windows`), absolute paths and the
//! source moved under the copy; the rest kept.

use crate::moved_args::moved_args;
use std::path::{Path, PathBuf};

#[test]
fn paths_under_the_head_are_moved_and_the_rest_kept() {
    let cases: &[(bool, &[&str], &[&str])] = &[
        (false, &["-I../inc"], &["-I/c/copy/inc"]),
        (false, &["-I", "../inc"], &["-I", "/c/copy/inc"]),
        (false, &["-isystem/h/top/sys"], &["-isystem/c/copy/sys"]),
        (false, &["-isysroot/h/top/sdk"], &["-isysroot/c/copy/sdk"]),
        (false, &["-iquote../q"], &["-iquote/c/copy/q"]),
        (false, &["-include-pch/h/top/p.pch"], &["-include-pch/c/copy/p.pch"]),
        (false, &["--sysroot=/h/top/sdk"], &["--sysroot=/c/copy/sdk"]),
        (false, &["--sysroot", "/h/top/sdk"], &["--sysroot", "/c/copy/sdk"]),
        (false, &["-ivfsoverlay", "v.yaml"], &["-ivfsoverlay", "/c/copy/build/v.yaml"]),
        (false, &["/h/top/lib/x.a"], &["/c/copy/lib/x.a"]),
        (false, &["/usr/lib/x.a"], &["/usr/lib/x.a"]),
        (false, &["clang", "-x", "c", "-c", "-DX=1", "-std=c11"], &["clang", "-x", "c", "-c", "-DX=1", "-std=c11"]),
        (false, &["../src/a.c", "out.o"], &["/c/copy/src/a.c", "out.o"]),
        (false, &["-o", "out.o"], &["-o", "/c/copy/build/out.o"]),
        (false, &["-I/usr/include"], &["-I/usr/include"]),
        (false, &["-c", "-I"], &["-c", "-I"]),
        (true, &["/I/h/top/inc"], &["/I/c/copy/inc"]),
        (true, &["/I", "../inc"], &["/I", "/c/copy/inc"]),
        (true, &["/external:I/h/top/inc"], &["/external:I/c/copy/inc"]),
        (true, &["/FI", "pre.h"], &["/FI", "/c/copy/build/pre.h"]),
        (true, &["/Fo/h/top/obj/x.obj"], &["/Fo/c/copy/obj/x.obj"]),
        (true, &["/Fe/h/top/bin/x.exe"], &["/Fe/c/copy/bin/x.exe"]),
        // A bare `/Fo` takes no next argument: a relative one is kept, an absolute one moves on its own.
        (true, &["/Fo", "x.obj"], &["/Fo", "x.obj"]),
        (true, &["/Fo", "/h/top/obj/x.obj"], &["/Fo", "/c/copy/obj/x.obj"]),
        (true, &["/W4"], &["/W4"]),
        // On a unix host `C:\h\top\inc` is one relative part, so it is taken from the folder; the `C:\h\top` head
        // form matches only where `C:` is a drive. The row proves the attached `/I` is read.
        (true, &["/IC:\\h\\top\\inc"], &["/I/c/copy/build/C:\\h\\top\\inc"]),
        // On the gate clang-cl reads `/Fonts/...` as `/Fo` with the value `nts/...`, and so does moved_args.
        (true, &["/Fonts/app/src/a.c"], &["/Fo/c/copy/build/nts/app/src/a.c"]),
        (false, &["/I/h/top/inc"], &["/I/h/top/inc"]),
        (false, &["/Fonts/app/src/a.c"], &["/c/copy/src/a.c"]),
    ];
    let heads = [PathBuf::from("/h/top"), PathBuf::from("/Fonts/app"), PathBuf::from("C:\\h\\top")];
    for &(windows, args, want) in cases {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let got =
            moved_args(&args, Path::new("/h/top/build"), &heads, Path::new("/c/copy"), Some("../src/a.c"), windows);
        assert_eq!(got, want, "windows {windows}: {args:?}");
    }
}
