// codechi:test zut
//! ZUT for moved_args.rs: path-valued flags (MSVC slash flags only when `windows`), absolute paths and the source
//! moved under the copy; the rest kept.

use super::moved_path_tests::copy;
use crate::moved_args::moved_args;
use std::path::{Path, PathBuf};

#[test]
fn paths_under_the_head_are_moved_and_the_rest_kept() {
    let cases: &[(bool, &[&str], &[&str])] = &[
        (false, &["-I../inc"], &[&format!("-I{}", copy("inc"))]),
        (false, &["-I", "../inc"], &["-I", &copy("inc")]),
        (false, &["-isystem/h/top/sys"], &[&format!("-isystem{}", copy("sys"))]),
        (false, &["-isysroot/h/top/sdk"], &[&format!("-isysroot{}", copy("sdk"))]),
        (false, &["-iquote../q"], &[&format!("-iquote{}", copy("q"))]),
        (false, &["-include-pch/h/top/p.pch"], &[&format!("-include-pch{}", copy("p.pch"))]),
        (false, &["--sysroot=/h/top/sdk"], &[&format!("--sysroot={}", copy("sdk"))]),
        (false, &["--sysroot", "/h/top/sdk"], &["--sysroot", &copy("sdk")]),
        (false, &["--sysroot", "../sdk"], &["--sysroot", &copy("sdk")]),
        (false, &["-ivfsoverlay", "v.yaml"], &["-ivfsoverlay", &copy("build/v.yaml")]),
        (false, &["/h/top/lib/x.a"], &[&if cfg!(windows) { "/h/top/lib/x.a".into() } else { copy("lib/x.a") }]),
        (false, &["/usr/lib/x.a"], &["/usr/lib/x.a"]),
        (false, &["clang", "-x", "c", "-c", "-DX=1", "-std=c11"], &["clang", "-x", "c", "-c", "-DX=1", "-std=c11"]),
        (false, &["../src/a.c", "out.o"], &[&copy("src/a.c"), "out.o"]),
        (false, &["-o", "out.o"], &["-o", &copy("build/out.o")]),
        (false, &["-I/usr/include"], &["-I/usr/include"]),
        (false, &["-c", "-I"], &["-c", "-I"]),
        (true, &["/I/h/top/inc"], &[&format!("/I{}", copy("inc"))]),
        (true, &["/I", "../inc"], &["/I", &copy("inc")]),
        (true, &["/external:I/h/top/inc"], &[&format!("/external:I{}", copy("inc"))]),
        (true, &["/FI", "pre.h"], &["/FI", &copy("build/pre.h")]),
        (true, &["/Fo/h/top/obj/x.obj"], &[&format!("/Fo{}", copy("obj/x.obj"))]),
        (true, &["/Fe/h/top/bin/x.exe"], &[&format!("/Fe{}", copy("bin/x.exe"))]),
        (true, &["/Fo", "x.obj"], &["/Fo", "x.obj"]),
        (
            true,
            &["/Fo", "/h/top/obj/x.obj"],
            &["/Fo", &if cfg!(windows) { "/h/top/obj/x.obj".into() } else { copy("obj/x.obj") }],
        ),
        (true, &["/W4"], &["/W4"]),
        (
            true,
            &["/IC:\\h\\top\\inc"],
            &[&format!("/I{}", copy(if cfg!(windows) { "inc" } else { "build/C:\\h\\top\\inc" }))],
        ),
        (true, &["/Fonts/app/src/a.c"], &[&format!("/Fo{}", copy("build/nts/app/src/a.c"))]),
        (false, &["/I/h/top/inc"], &["/I/h/top/inc"]),
        (false, &["/Fonts/app/src/a.c"], &[&if cfg!(windows) { "/Fonts/app/src/a.c".into() } else { copy("src/a.c") }]),
    ];
    let heads = [PathBuf::from("/h/top"), PathBuf::from("/Fonts/app"), PathBuf::from("C:\\h\\top")];
    for &(windows, args, want) in cases {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let got =
            moved_args(&args, Path::new("/h/top/build"), &heads, Path::new("/c/copy"), Some("../src/a.c"), windows);
        assert_eq!(got, want, "windows {windows}: {args:?}");
    }
}
