//! `null_device`: the platform's null device, the file an engine is pointed at so it reads or writes nothing.

/// The null device as a string literal, so it can sit in `concat!` inside an entry's `&'static` arguments:
/// `/dev/null` on unix, `nul` on Windows. Lowercase `nul` because mypy compares `--cache-dir` with Python's
/// `os.devnull` (`nul`) case-sensitively; Go, Node and Python open the device name in any case.
#[cfg(not(windows))]
macro_rules! null_device {
    () => {
        "/dev/null"
    };
}

#[cfg(windows)]
macro_rules! null_device {
    () => {
        "nul"
    };
}

pub(crate) use null_device;

/// The null device as a `&str`, for a caller that needs a path rather than a literal.
pub(crate) const NULL_DEVICE: &str = null_device!();
