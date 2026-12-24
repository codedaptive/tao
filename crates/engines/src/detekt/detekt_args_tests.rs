// codechi:test zut
use super::detekt_args;
use crate::operand::operand;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const LAYER: &str = "/tmp/cctao-detekt-1-0.yml";
const REPORT: &str = "/tmp/cctao-detekt-report-1-1.sarif";

fn arguments(files: &[PathBuf], config: Option<&Path>, layer: &Path, report: &Path) -> Result<Vec<OsString>, String> {
    let build = detekt_args(files, config, layer)?;
    let paths: Vec<_> = files.iter().map(|path| operand(path)).collect();
    Ok(build(&paths, report))
}

enum Want {
    Args(Vec<String>),
    Why(&'static str),
}

#[test]
fn detekt_args_cases() {
    let comma = "cannot give detekt the path src/a,b.kt: detekt splits its paths on `,` and `;`";
    let semicolon = "cannot give detekt the path /w/kt/lint;old.yml: detekt splits its paths on `,` and `;`";
    let rows: Vec<(&str, Vec<String>, Option<&str>, Want)> = vec![
        (
            "two files and the repository's config",
            vec!["src/Demo.kt".into(), "build.gradle.kts".into()],
            Some("/w/kt/detekt.yml"),
            Want::Args(vec![
                "--input".into(),
                "./src/Demo.kt,./build.gradle.kts".into(),
                "--config".into(),
                format!("/w/kt/detekt.yml,{LAYER}"),
                "--report".into(),
                format!("sarif:{REPORT}"),
            ]),
        ),
        (
            "one file and no config",
            vec!["Main.kt".into()],
            None,
            Want::Args(vec!["--input".into(), "./Main.kt".into(), "--config".into(), LAYER.into(), "--report".into(), format!("sarif:{REPORT}")]),
        ),
        (
            "option-like files",
            vec!["-x.kt".into(), "--fix/inside.kt".into()],
            None,
            Want::Args(vec![
                "--input".into(),
                "./-x.kt,./--fix/inside.kt".into(),
                "--config".into(),
                LAYER.into(),
                "--report".into(),
                format!("sarif:{REPORT}"),
            ]),
        ),
        ("a file holding a comma", vec!["src/Ok.kt".into(), "src/a,b.kt".into()], None, Want::Why(comma)),
        ("a config holding a semicolon", vec!["Main.kt".into()], Some("/w/kt/lint;old.yml"), Want::Why(semicolon)),
    ];
    for (name, files, config, want) in rows {
        let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
        let got = arguments(&files, config.map(Path::new), Path::new(LAYER), Path::new(REPORT));
        match want {
            Want::Args(args) => assert_eq!(got, Ok(args.into_iter().map(OsString::from).collect()), "{name}"),
            Want::Why(why) => assert_eq!(got, Err(why.to_string()), "{name}"),
        }
    }
    let verbatim = arguments(
        &[PathBuf::from("Main.kt")],
        Some(Path::new(r"\\?\C:\w\kt\detekt.yml")),
        Path::new(r"\\?\C:\t\cctao-detekt-1-0.yml"),
        Path::new(r"\\?\C:\t\cctao-detekt-report-1-1.sarif"),
    );
    let want = ["--input", "./Main.kt", "--config", r"C:\w\kt\detekt.yml,C:\t\cctao-detekt-1-0.yml", "--report", r"sarif:C:\t\cctao-detekt-report-1-1.sarif"];
    assert_eq!(verbatim, Ok(want.map(OsString::from).to_vec()), "verbatim paths");
}
