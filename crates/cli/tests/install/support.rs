use cli::{run_install, run_uninstall, Harness, InstallArgs, InstallHost};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct RemovalHook<F> {
    pub trigger: String,
    pub pending: Vec<u8>,
    pub action: F,
    pub result: Option<io::Result<()>>,
}

impl<F: FnMut() -> io::Result<()>> Write for RemovalHook<F> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.pending.extend_from_slice(bytes);
        while let Some(end) = self.pending.iter().position(|byte| *byte == b'\n') {
            if self.result.is_none() && self.pending[..end] == *self.trigger.as_bytes() {
                self.result = Some((self.action)());
            }
            self.pending.drain(..=end);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

static NEXT: AtomicUsize = AtomicUsize::new(0);
pub const EXE_BYTES: &[u8] = b"fake cctao executable\n";

pub struct Fixture {
    pub root: PathBuf,
    pub host: InstallHost,
}

impl Fixture {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "cctao-install-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let home = root.join("home");
        let cwd = root.join("project");
        let path = root.join("path");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&cwd).unwrap();
        fs::create_dir(&path).unwrap();
        let exe = root.join("source").join("cctao");
        executable(&exe, EXE_BYTES);
        let host = InstallHost {
            home,
            path_var: Some(path.into_os_string()),
            exe,
            cwd,
            prefixes: vec![],
            interactive: false,
        };
        Self { root, host }
    }

    pub fn install(&self, args: &InstallArgs) -> (u8, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let status = run_install(args, &self.host, &host::Disk, &mut |_| panic!("unexpected picker"), &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    pub fn uninstall(&self) -> (u8, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let status = run_uninstall(&self.host, &ports_fakes::FakeClock::new(0), &host::Disk, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

pub fn executable(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    // Unix file mode: Windows starts a program by its extension, so the file needs no mode there.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Where install places the binary under `home`: `.local/bin/cctao`, `cctao.exe` on Windows (SPEC-platforms, Names
/// and folders).
pub fn binary(home: &Path) -> PathBuf {
    home.join(".local").join("bin").join(if cfg!(windows) { "cctao.exe" } else { "cctao" })
}

#[cfg(unix)]
pub fn with_mode<T>(path: &Path, mode: u32, run: impl FnOnce() -> T) -> T {
    use std::os::unix::fs::PermissionsExt;
    let original = fs::metadata(path).unwrap().permissions();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let result = run();
    fs::set_permissions(path, original).unwrap();
    result
}

pub fn detected(fixture: &Fixture) {
    fs::create_dir(fixture.host.home.join(".claude")).unwrap();
    fs::create_dir(fixture.host.home.join(".grok")).unwrap();
}

pub fn skill(base: &Path, folder: &str) -> PathBuf {
    base.join(folder).join("skills").join("cctao").join("SKILL.md")
}

#[derive(Debug, PartialEq, Eq)]
pub enum Entry {
    Dir,
    File(Vec<u8>),
    Link(PathBuf),
}

pub fn snapshot(root: &Path) -> BTreeMap<PathBuf, Entry> {
    fn visit(root: &Path, dir: &Path, result: &mut BTreeMap<PathBuf, Entry>) {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            let kind = fs::symlink_metadata(&path).unwrap().file_type();
            let entry = if kind.is_symlink() {
                Entry::Link(fs::read_link(&path).unwrap())
            } else if kind.is_dir() {
                visit(root, &path, result);
                Entry::Dir
            } else {
                Entry::File(fs::read(&path).unwrap())
            };
            result.insert(path.strip_prefix(root).unwrap().to_path_buf(), entry);
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

#[cfg(windows)]
pub fn folder_link(target: &std::path::Path, link: &std::path::Path) {
    let native = |path: &std::path::Path| path.components().collect::<PathBuf>().into_os_string();
    let args = vec!["/C".into(), "mklink".into(), "/J".into(), native(link), native(target)];
    let made = procio::run(
        &procio::Cmd { args, ..procio::Cmd::new("cmd") },
        &host::SystemClock::new(),
    )
    .unwrap();
    assert_eq!(made.code, Some(0), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
}

pub fn interactive_install(
    fixture: &Fixture,
    pick: &mut dyn FnMut(&[Harness]) -> io::Result<Vec<Harness>>,
) -> (u8, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = run_install(&InstallArgs::default(), &fixture.host, &host::Disk, pick, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap())
}
