// codechi:test zut
use super::plan_import::plan_import;
use engines::ruff::SettingsVerdict;
use ports_fakes::FakeFiles;
use rules::RuleFile;
use std::path::Path;

#[test]
fn plan_import_files_rows() {
    let project = Path::new(if cfg!(windows) { r"C:\" } else { "/" }).join("cctao-plan-import-fake-project");
    let rules = project.join("tao.toml");
    let settings = project.join("ruff.toml");
    let tao_ruff = project.join("tao-ruff.toml");
    let old = project.join("ruff.toml.old");
    let original = "version = 1\n";
    let mut failed = Vec::new();
    for (label, file, reason) in [
        ("dry run plans on the fake", "", ""),
        ("rule file a symbolic link", "tao.toml", "is a symbolic link"),
        ("rule file a reparse point", "tao.toml", "is a reparse point"),
        ("rule file a folder", "tao.toml", "is not a file"),
        ("settings a symbolic link", "ruff.toml", "is a symbolic link"),
        ("settings a reparse point", "ruff.toml", "is a reparse point"),
        ("tao-ruff.toml already there", "tao-ruff.toml", "is already there"),
        ("tao-ruff.toml a dangling link", "tao-ruff.toml", "is already there"),
        ("old name a dangling link", "ruff.toml.old", "is already there"),
        ("rule file missing", "tao.toml", "cannot read"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let contents = if label == "old name a dangling link" {
                "select = [\"F\"]\n"
            } else {
                "select = [\"F\"]\nline-length = 88\n"
            };
            let files = FakeFiles::new().with_folder(&project).with_file(&settings, contents);
            let files = match label {
                "rule file missing" => files,
                "rule file a symbolic link" => files
                    .with_file(project.join("real-tao.toml"), original)
                    .with_link(&rules, "real-tao.toml"),
                "rule file a folder" => files.with_folder(&rules),
                _ => files.with_file(&rules, original),
            };
            let files = match label {
                "rule file a reparse point" => files.with_reparse_point(&rules),
                "settings a symbolic link" => files
                    .with_file(project.join("real.toml"), contents)
                    .with_link(&settings, "real.toml"),
                "settings a reparse point" => files.with_reparse_point(&settings),
                "tao-ruff.toml already there" => files.with_file(&tao_ruff, "occupied"),
                "tao-ruff.toml a dangling link" => files.with_link(&tao_ruff, "missing.toml"),
                "old name a dangling link" => files.with_link(&old, "missing.toml"),
                _ => files,
            };
            let plan = plan_import(&files, &rules, &RuleFile::new(project.clone()), &project, &|_| {
                SettingsVerdict::Accepted
            });
            if label == "dry run plans on the fake" {
                let plan = plan.unwrap_or_else(|error| panic!("{label}: {error:?}"));
                assert_eq!(plan.settings, settings, "{label}");
                assert_eq!(plan.old, old, "{label}");
                assert_eq!(plan.tao_ruff.as_ref().map(|(path, _)| path), Some(&tao_ruff), "{label}");
                assert_eq!(plan.edit.text, concat!(
                    "version = 1\n\n",
                    "[[rule]]\n",
                    "id = \"ruff-f\"\n",
                    "engine = \"ruff\"\n",
                    "kind = \"quality\"\n",
                    "check = \"F\"\n",
                    "severity = \"warning\"\n",
                    "fix = \"Follow ruff's advice for F, or turn it off in tao.toml.\"\n",
                    "config = \"tao-ruff.toml\"\n",
                ), "{label}");
                assert_eq!(plan.original, original, "{label}");
            } else {
                let error = match plan {
                    Err(error) => error,
                    Ok(plan) => panic!("{label}: unexpectedly planned {plan:?}"),
                };
                let path = project.join(file);
                if reason == "cannot read" {
                    assert!(error.what.starts_with(&format!("cannot read {}: ", path.display())), "{label}: {}", error.what);
                } else {
                    assert_eq!(error.what, format!("{} {reason}", path.display()), "{label}");
                    let fix = if reason == "is already there" {
                        format!("Move {} aside, then import again.", path.display())
                    } else {
                        format!("replace {} with the file itself, then import again", path.display())
                    };
                    assert_eq!(error.fix, fix, "{label}");
                }
            }
        });
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
