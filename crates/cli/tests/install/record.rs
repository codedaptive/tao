// codechi:test zit
use crate::support::{binary, skill, snapshot, Fixture};
#[cfg(windows)]
use crate::support::folder_link;
use cli::{run_install, InstallArgs};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

/// A folder name that is not valid UTF-8: a byte 0xff on unix, an unpaired surrogate on Windows.
#[cfg(unix)]
fn not_utf8() -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(b"h\xff".to_vec())
}

/// A folder name that is not valid UTF-8: a byte 0xff on unix, an unpaired surrogate on Windows.
#[cfg(windows)]
fn not_utf8() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&[u16::from(b'h'), 0xd800])
}

#[test]
fn a_home_that_is_not_utf8_refuses_install() {
    let mut f = Fixture::new();
    f.host.home = f.root.join(not_utf8());
    let before = snapshot(&f.root);
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1);
    assert!(err.contains("UTF-8"), "{err}");
    assert_eq!(snapshot(&f.root), before);
}

#[test]
fn a_directory_at_the_record_path_is_refused_by_install_and_uninstall() {
    let f = Fixture::new();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    fs::create_dir_all(&record).unwrap();
    fs::write(record.join("keep"), b"keep").unwrap();
    let before = snapshot(&f.host.home);
    let why = format!("{} is not a file, not the install record cctao install writes", record.display());
    for command in ["install", "uninstall"] {
        let (status, _, err) = if command == "install" { f.install(&InstallArgs::default()) } else { f.uninstall() };
        assert_eq!(status, 1, "{command}: {err}");
        assert!(err.lines().any(|line| line == format!("cctao: cannot {command}: {why}")), "{err}");
        assert_eq!(snapshot(&f.host.home), before, "{command}");
    }
}

#[test]
fn non_utf8_record_stops_uninstall_without_removing_anything() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    fs::write(record, [0xff, 0xfe]).unwrap();
    let before = snapshot(&f.host.home);
    let (status, _, err) = f.uninstall();
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("UTF-8"), "{err}");
    assert_eq!(snapshot(&f.host.home), before);
}

#[cfg(unix)]
#[test]
fn record_open_denied_stops_uninstall_without_removing_anything() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    let before = snapshot(&f.host.home);
    let (status, _, err) = crate::support::with_mode(&record, 0o000, || f.uninstall());
    assert_eq!(status, 1, "{err}");
    assert!(err.starts_with("cctao: cannot uninstall: Permission denied"), "{err}");
    assert_eq!(snapshot(&f.host.home), before);
}

#[cfg(unix)]
#[test]
fn record_metadata_denied_stops_install_before_placement() {
    let f = Fixture::new();
    let state = f.host.home.join(".local").join("state").join("cctao");
    fs::create_dir_all(&state).unwrap();
    let before = snapshot(&f.host.home);
    let (status, _, err) = crate::support::with_mode(&state, 0o600, || f.install(&InstallArgs::default()));
    assert_eq!(status, 1, "{err}");
    assert!(err.starts_with("cctao: cannot install: Permission denied"), "{err}");
    assert_eq!(snapshot(&f.host.home), before);
}

struct BlockRecord {
    record: PathBuf,
    saved: PathBuf,
    output: Vec<u8>,
    blocked: bool,
    moved: bool,
}

impl Write for BlockRecord {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.output.extend_from_slice(bytes);
        if !self.blocked && self.output.split(|byte| *byte == b'\n').any(|line| line.starts_with(b"placed ")) {
            if self.record.exists() {
                fs::rename(&self.record, &self.saved)?;
                self.moved = true;
            }
            fs::create_dir(&self.record)?;
            fs::write(self.record.join("blocker"), b"keep")?;
            self.blocked = true;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn install_with_blocked_record(f: &Fixture, args: &InstallArgs) -> (String, String) {
    let state = f.host.home.join(".local").join("state").join("cctao");
    let mut out = BlockRecord {
        record: state.join("installed"),
        saved: f.root.join("saved-record"),
        output: Vec::new(),
        blocked: false,
        moved: false,
    };
    let mut err = Vec::new();
    let status = run_install(args, &f.host, &host::Disk, &mut |_| panic!("unexpected picker"), &mut out, &mut err);
    assert_eq!(status, 1);
    assert!(out.blocked, "the placed line must trigger the record blocker");
    assert_eq!(fs::read(out.record.join("blocker")).unwrap(), b"keep");
    assert!(fs::read_dir(&state).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().ends_with(".installing")));
    fs::remove_dir_all(&out.record).unwrap();
    if out.moved {
        fs::rename(&out.saved, &out.record).unwrap();
    }
    (String::from_utf8(out.output).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn first_install_failed_record_names_every_uncovered_path() {
    let f = Fixture::new();
    let (_, err) = install_with_blocked_record(&f, &InstallArgs::default());
    let binary = binary(&f.host.home);
    assert_eq!(f.uninstall().0, 0);
    assert!(binary.exists());
    let expected = format!(
        "next: The install record was not written, so cctao uninstall will not remove what this run placed. Remove these by hand: {}; then remove each of these folders only if it is empty: {}, {}, {}, {}; or fix the cause and run cctao install again.",
        binary.display(),
        f.host.home.join(".local").join("bin").display(),
        f.host.home.join(".local").join("state").join("cctao").display(),
        f.host.home.join(".local").join("state").display(),
        f.host.home.join(".local").display(),
    );
    assert_eq!(err.lines().find(|line| line.starts_with("next: ")).unwrap(), expected);
}

#[test]
fn reinstall_failed_record_with_nothing_added_remains_covered() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    let (_, err) = install_with_blocked_record(&f, &InstallArgs::default());
    let binary = binary(&f.host.home);
    assert_eq!(f.uninstall().0, 0);
    assert!(!binary.exists());
    assert_eq!(
        err.lines().find(|line| line.starts_with("next: ")).unwrap(),
        "next: The install record was not written; the earlier record is kept and names everything this run placed, so cctao uninstall still covers it. Fix the cause and run cctao install again."
    );
}

#[test]
fn reinstall_failed_record_names_new_skill_paths_as_uncovered() {
    let f = Fixture::new();
    assert_eq!(f.install(&InstallArgs::default()).0, 0);
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let args = InstallArgs { yes: true, ..Default::default() };
    let (out, err) = install_with_blocked_record(&f, &args);
    let file = skill(&f.host.home, ".claude");
    assert!(out.lines().any(|line| line == format!("wired skill {}", file.display())), "{out}");
    assert_eq!(f.uninstall().0, 0);
    assert!(!binary(&f.host.home).exists());
    assert!(file.exists());
    let expected = format!(
        "next: The install record was not written; the earlier record is kept, so cctao uninstall covers what it names but not what this run added. Remove these by hand: {}; then remove each of these folders only if it is empty: {}, {}; or fix the cause and run cctao install again.",
        file.display(),
        f.host.home.join(".claude").join("skills").join("cctao").display(),
        f.host.home.join(".claude").join("skills").display(),
    );
    assert_eq!(err.lines().find(|line| line.starts_with("next: ")).unwrap(), expected);
}

// Symbolic link: Windows makes one only in Developer Mode or with admin rights.
#[cfg(unix)]
#[test]
fn a_symlink_at_the_record_path_is_refused_and_its_target_untouched() {
    let f = Fixture::new();
    let victim2 = f.root.join("victim2");
    fs::write(&victim2, b"keep").unwrap();
    let victim = f.root.join("victim");
    let victim_contents = format!("file {}\n", victim2.display());
    fs::write(&victim, &victim_contents).unwrap();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&victim, &record).unwrap();

    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1);
    assert!(err.lines().any(|line| line == format!("cctao: cannot install: {} is a symbolic link, not the install record cctao install writes (override: install_record_through_links)", record.display())), "{err}");
    assert_eq!(fs::read(&victim).unwrap(), victim_contents.as_bytes());
    assert_eq!(fs::read(&victim2).unwrap(), b"keep");
    assert!(!binary(&f.host.home).exists());
    assert!(fs::symlink_metadata(&record).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&record).unwrap(), victim);

    let (status, _, err) = f.uninstall();
    assert_eq!(status, 1);
    assert!(err.lines().any(|line| line == format!("cctao: cannot uninstall: {} is a symbolic link, not the install record cctao install writes (override: install_record_through_links)", record.display())), "{err}");
    assert_eq!(fs::read(&victim2).unwrap(), b"keep");
    assert_eq!(fs::read(&victim).unwrap(), victim_contents.as_bytes());
}

#[cfg(unix)]
#[test]
fn override_record_file_link_installs_and_uninstalls_at_target() {
    let f = Fixture::new();
    let config = f.host.home.join(".config/cctao/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "[refusal_overrides]\ninstall_record_through_links = true\n").unwrap();
    let record = f.host.home.join(".local/state/cctao/installed");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    let target = f.root.join("target-record");
    fs::write(&target, "").unwrap();
    std::os::unix::fs::symlink(&target, &record).unwrap();
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 0, "{err}");
    assert!(fs::read_to_string(&target).unwrap().contains(binary(&f.host.home).to_str().unwrap()));
    assert_eq!(fs::read_link(&record).unwrap(), target);
    let (status, _, err) = f.uninstall();
    assert_eq!(status, 0, "{err}");
    assert!(!target.exists());
    assert!(!binary(&f.host.home).exists());
    assert_eq!(fs::read_link(&record).unwrap(), target);
}

#[test]
fn override_record_link_to_folder_is_refused() {
    let f = Fixture::new();
    let config = f.host.home.join(".config").join("cctao").join("config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "[refusal_overrides]\ninstall_record_through_links = true\n").unwrap();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    let target = f.root.join("target-folder");
    fs::create_dir(&target).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &record).unwrap();
    #[cfg(windows)]
    folder_link(&target, &record);
    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1, "{err}");
    let why = format!("cctao: cannot install: {} is not a file, not the install record cctao install writes", record.display());
    assert!(err.lines().any(|line| line == why), "{err}");
    assert!(!binary(&f.host.home).exists());
    assert!(fs::symlink_metadata(&record).unwrap().file_type().is_symlink());
    assert_eq!(fs::canonicalize(&record).unwrap(), fs::canonicalize(&target).unwrap());
}

#[cfg(windows)]
#[test]
fn reparse_record_junction_is_refused_by_install_and_uninstall() {
    let f = Fixture::new();
    let target = f.root.join("target");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep"), b"keep").unwrap();
    let record = f.host.home.join(".local").join("state").join("cctao").join("installed");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    folder_link(&target, &record);
    let why = format!("{} is a reparse point, not the install record cctao install writes (override: install_record_through_links)", record.display());

    let (status, _, err) = f.install(&InstallArgs::default());
    assert_eq!(status, 1);
    assert!(err.contains(&why), "{err}");
    assert!(!binary(&f.host.home).exists());
    assert_eq!(fs::read(target.join("keep")).unwrap(), b"keep");

    let (status, _, err) = f.uninstall();
    assert_eq!(status, 1);
    assert!(err.contains(&why), "{err}");
    assert_eq!(fs::read(target.join("keep")).unwrap(), b"keep");
}
