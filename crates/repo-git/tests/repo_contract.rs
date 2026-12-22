// codechi:test zit
use ports_fakes::{repo_contract, RepoScenario};
use repo_git::GitRepo;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn git_repo_contract() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("repo-git-{}-{nonce}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let place = Place(path);
    repo_contract(|scenario| {
        let root = program_path::strip_verbatim_disk(&place.0.canonicalize().unwrap());
        populate(&root, scenario);
        (GitRepo::default(), root)
    });
}

fn populate(root: &Path, scenario: &RepoScenario) {
    let repo = root.join("repo");
    fs::create_dir(&repo).unwrap();
    let config = root.join("empty-config");
    fs::write(&config, b"").unwrap();
    let person = &scenario.person;
    let git = |args: &[&str]| {
        let mut command = procio::Cmd::new("git");
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove.push(key);
            }
        }
        command.cwd = Some(repo.clone());
        command.env = vec![
            ("HOME".into(), root.into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), config.as_os_str().into()),
            ("GIT_AUTHOR_NAME".into(), person.name.as_str().into()),
            ("GIT_AUTHOR_EMAIL".into(), person.email.as_str().into()),
            ("GIT_AUTHOR_DATE".into(), person.date.as_str().into()),
            ("GIT_COMMITTER_NAME".into(), person.name.as_str().into()),
            ("GIT_COMMITTER_EMAIL".into(), person.email.as_str().into()),
            ("GIT_COMMITTER_DATE".into(), person.date.as_str().into()),
        ];
        command.args = ["-c", "commit.gpgsign=false", "-c", "init.defaultBranch=main"]
            .into_iter()
            .chain(args.iter().copied())
            .map(Into::into)
            .collect();
        let output = procio::run(&command, &host::SystemClock::default())
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(output.code == Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    };
    git(&["init"]);
    write_files(&repo, &scenario.base_files);
    git(&["add", "-A"]);
    git(&["commit", "-m", &scenario.base_message]);
    git(&["branch", "base"]);
    git(&["rm", "-r", "--", "."]);
    write_files(&repo, &scenario.tip_files);
    git(&["add", "-A"]);
    git(&["commit", "-m", &scenario.tip_message]);
    fs::create_dir(root.join("plain")).unwrap();
    fs::write(root.join("afile"), b"").unwrap();
    fs::create_dir(repo.join("sub")).unwrap();
    write_files(&repo, &scenario.work_files);
    write_files(&repo, &scenario.untracked);
    write_files(&repo, &scenario.ignored);
}

fn write_files(repo: &Path, files: &[(String, Vec<u8>)]) {
    for (name, bytes) in files {
        let path = repo.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
}
