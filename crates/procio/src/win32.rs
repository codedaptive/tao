//! `win32`: the kernel32 calls that put a child and all it starts in a job object, and end that job.
//!
//! All the `unsafe` in procio is in this file: these few safe functions are the only way the rest of the crate
//! reaches the OS by hand. It exports no `pub` item (each exported function is `pub(crate)`), so the charter's
//! one-public-symbol rule (rule 1) needs no exception. The declarations are written out because procio depends on
//! nothing (no windows-sys).
//!
//! Why each call is sound:
//! - Handles: every handle an OS call returns becomes an `OwnedHandle` at once, through `HandleOrNull` or
//!   `HandleOrInvalid`, which reject the call's failure value; so each handle is closed once, on every path, and every
//!   handle passed in is borrowed from a live `OwnedHandle` or from the caller's live `Child`.
//! - `THREADENTRY32`: laid out as the Windows header lays it out (seven 32-bit fields, 28 bytes, checked at compile
//!   time), with `dwSize` set before `Thread32First` so the OS writes no more than that.
//! - Pointers: `CreateJobObjectW` takes two nulls (default security, no name); every other pointer points at a local
//!   that outlives the call. The OS keeps none of them after it returns.
//!
//! No unit tests: a ZUT uses for real only pure code (rules/global.md rule 11), and these functions drive OS
//! processes. They are proved, through `run`, by the ZITs in `tests/run_windows.rs` (`timeout_kills_cmd`,
//! `timeout_kills_a_grandchild_holding_stdout`).

use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, HandleOrInvalid, HandleOrNull, OwnedHandle, RawHandle};

type Bool = i32;

/// `TH32CS_SNAPTHREAD`: a snapshot of every thread in the system.
const TH32CS_SNAPTHREAD: u32 = 0x4;
/// `THREAD_SUSPEND_RESUME`: the one right `ResumeThread` needs.
const THREAD_SUSPEND_RESUME: u32 = 0x2;

/// One thread in a toolhelp snapshot; named as in the Windows header so it can be checked against it.
#[repr(C)]
#[allow(non_snake_case, clippy::upper_case_acronyms)]
struct THREADENTRY32 {
    dwSize: u32,
    cntUsage: u32,
    th32ThreadID: u32,
    th32OwnerProcessID: u32,
    tpBasePri: i32,
    tpDeltaPri: i32,
    dwFlags: u32,
}

const _: () = assert!(std::mem::size_of::<THREADENTRY32>() == 28);

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> HandleOrNull;
    fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> Bool;
    fn TerminateJobObject(job: RawHandle, exit_code: u32) -> Bool;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HandleOrInvalid;
    fn Thread32First(snapshot: RawHandle, entry: *mut THREADENTRY32) -> Bool;
    fn Thread32Next(snapshot: RawHandle, entry: *mut THREADENTRY32) -> Bool;
    fn OpenThread(access: u32, inherit: Bool, thread_id: u32) -> HandleOrNull;
    fn ResumeThread(thread: RawHandle) -> u32;
}

/// A new job object with no name and no limits: a process in it lives on when the job's handle closes.
pub(crate) fn create_job() -> io::Result<OwnedHandle> {
    // SAFETY: both pointers are null, which CreateJobObjectW takes as "default security, no name".
    let job = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
    OwnedHandle::try_from(job).map_err(|_| io::Error::last_os_error())
}

/// Puts `process` in `job`; every process it starts from then on is in the job too.
pub(crate) fn assign_to_job(job: &OwnedHandle, process: RawHandle) -> io::Result<()> {
    // SAFETY: `job` is a live owned handle; `process` is the caller's live child's handle.
    checked(unsafe { AssignProcessToJobObject(job.as_raw_handle(), process) })
}

/// Ends every process in `job`, each with exit code 1.
pub(crate) fn terminate_job(job: &OwnedHandle) -> io::Result<()> {
    // SAFETY: `job` is a live owned handle.
    checked(unsafe { TerminateJobObject(job.as_raw_handle(), 1) })
}

/// Resumes every thread of process `pid`: a child started suspended has one, its main thread. No thread found is an
/// error, since the child would then never start.
pub(crate) fn resume_threads_of(pid: u32) -> io::Result<()> {
    // SAFETY: no pointers; the result is checked for INVALID_HANDLE_VALUE by `try_from`.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    let snapshot = OwnedHandle::try_from(snapshot).map_err(|_| io::Error::last_os_error())?;
    let mut entry = THREADENTRY32 {
        dwSize: 28,
        cntUsage: 0,
        th32ThreadID: 0,
        th32OwnerProcessID: 0,
        tpBasePri: 0,
        tpDeltaPri: 0,
        dwFlags: 0,
    };
    let mut found = false;
    // SAFETY: `snapshot` is live; `entry` is a local of the declared size with `dwSize` set.
    let mut more = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            resume_thread(entry.th32ThreadID)?;
            found = true;
        }
        // SAFETY: as for Thread32First.
        more = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) } != 0;
    }
    if found {
        return Ok(());
    }
    Err(io::Error::other("no thread of the child process was found to resume"))
}

/// Opens thread `tid` and resumes it; the thread's handle closes on return.
fn resume_thread(tid: u32) -> io::Result<()> {
    // SAFETY: no pointers; the result is checked for null by `try_from`.
    let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, tid) };
    let thread = OwnedHandle::try_from(thread).map_err(|_| io::Error::last_os_error())?;
    // SAFETY: `thread` is a live owned handle opened with THREAD_SUSPEND_RESUME.
    match unsafe { ResumeThread(thread.as_raw_handle()) } {
        u32::MAX => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// A BOOL result: zero is the failure whose cause is the thread's last OS error.
fn checked(result: Bool) -> io::Result<()> {
    match result {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}
