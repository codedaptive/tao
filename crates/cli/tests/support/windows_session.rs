//! The Windows session a test gives the programs it runs: `WINDOWS_SESSION` names the variables passed from the parent
//! when it has them. The validation target's `clean_env` uses it alone; `windows_home_env` builds a child's env from it.

/// SystemRoot, TEMP and TMP, then the machine-wide variables of a Windows session. TEMP and TMP pass from the parent
/// unchanged: they are scratch space, not where cctao, git or an engine keeps a user's own files, so the per-user
/// variables a test replaces are USERPROFILE, APPDATA and LOCALAPPDATA alone (set under the test's home), and a
/// child's `std::env::temp_dir()`, which reads TMP and TEMP on Windows, is the parent's (SPEC-platforms, The home
/// folder).
pub const WINDOWS_SESSION: &[&str] = &[
    "SystemRoot",
    "TEMP",
    "TMP",
    "windir",
    "SystemDrive",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "ALLUSERSPROFILE",
    "PUBLIC",
    "PATHEXT",
    "OS",
    "PROCESSOR_ARCHITECTURE",
    "NUMBER_OF_PROCESSORS",
];
