use crate::support::{binary, skill, snapshot, Fixture};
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
    let status = run_install(args, &f.host, &mut |_| panic!("unexpected picker"), &mut out, &mut err);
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
    assert!(err.contains("symbolic link"), "{err}");
    assert_eq!(fs::read(&victim).unwrap(), victim_contents.as_bytes());
    assert_eq!(fs::read(&victim2).unwrap(), b"keep");
    assert!(!binary(&f.host.home).exists());
    assert!(fs::symlink_metadata(&record).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&record).unwrap(), victim);

    assert_eq!(f.uninstall().0, 1);
    assert_eq!(fs::read(&victim2).unwrap(), b"keep");
    assert_eq!(fs::read(&victim).unwrap(), victim_contents.as_bytes());
}

#[cfg(windows)]
fn folder_link(target: &std::path::Path, link: &std::path::Path) {
    let native = |path: &std::path::Path| path.components().collect::<PathBuf>().into_os_string();
    let args = vec!["/C".into(), "mklink".into(), "/J".into(), native(link), native(target)];
    let made = procio::run(&procio::Cmd { args, ..procio::Cmd::new("cmd") }).unwrap();
    assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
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
    let why = format!("{} is a reparse point, not the install record cctao install writes", record.display());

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
