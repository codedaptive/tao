// codechi:test zut
use super::config_trust::config_trust as subject;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn config_trust() {
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let repo = root.join("repo");
    let second = root.join("second");
    let outside = root.join("outside");
    let inside = repo.join("config.toml");
    let other = second.join("config.toml");
    let linked = outside.join("link.toml");
    let files = FakeFiles::new().with_folder(&repo).with_folder(&second).with_folder(&outside)
        .with_file(&inside, "").with_file(&other, "").with_file(outside.join("config.toml"), "")
        .with_link(&linked, inside.to_string_lossy().into_owned());
    for (name, config, repos, expected) in [
        ("outside", outside.join("config.toml"), vec![repo.clone()], None),
        ("inside", inside.clone(), vec![repo.clone()], Some(format!("it lies inside the repository being checked, {}", repo.display()))),
        ("linked inside", linked, vec![repo.clone()], Some(format!("it lies inside the repository being checked, {}", repo.display()))),
        ("second", other, vec![repo.clone(), second.clone()], Some(format!("it lies inside the repository being checked, {}", second.display()))),
        ("no repositories", inside.clone(), vec![], None),
        ("missing config without repositories", outside.join("missing"), vec![], None),
        ("missing config", outside.join("missing"), vec![repo.clone()], Some("cannot tell whether it lies inside the repository being checked: no such file or folder".into())),
        ("missing repository", inside.clone(), vec![root.join("missing")], Some("cannot tell whether it lies inside the repository being checked: no such file or folder".into())),
    ] {
        assert_eq!(subject(&files, &config, &repos), expected, "{name}");
    }
}
