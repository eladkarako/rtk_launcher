use anyhow::{Context, Result};
use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};

const IS_WINDOWS: bool = cfg!(windows);
const NOT_FOUND_EXIT_CODE: i32 = 127;
const DEFAULT_FAILURE_EXIT_CODE: i32 = 1;
const SIGNAL_EXIT_BASE: i32 = 128;

fn main() -> ExitCode {
    let code = match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("rtk_launcher: {err:#}");
            NOT_FOUND_EXIT_CODE
        }
    };
    ExitCode::from(code as u8)
}

fn run() -> Result<i32> {
    let exe = env::current_exe()
        .context("failed to determine launcher path")?;
    let launcher_dir = launcher_dir(&exe)
        .context("launcher has no parent directory")?;
    let stem =
        file_stem(&exe).context("launcher has no file name")?;

    let rtk = rtk_path(&launcher_dir);
    if !rtk.is_file() {
        eprintln!(
            "rtk_launcher: {} not found at {}",
            rtk_file_name(),
            rtk.display()
        );
        return Ok(NOT_FOUND_EXIT_CODE);
    }

    let child_args = build_child_args(&stem, env::args_os().skip(1));
    let original_path = env::var_os("PATH").unwrap_or_default();
    let cleaned_path =
        filter_path(&original_path, &launcher_dir, IS_WINDOWS);

    install_signal_handler()?;

    match Command::new(&rtk)
        .args(&child_args)
        .env("PATH", &cleaned_path)
        .status()
    {
        Ok(status) => Ok(status_to_exit_code(status)),
        Err(err) => {
            eprintln!(
                "rtk_launcher: failed to start {}: {err}",
                rtk_file_name()
            );
            Ok(NOT_FOUND_EXIT_CODE)
        }
    }
}

/// Keeps the launcher alive while the child runs. The child shares the
/// terminal, so Ctrl+C (and Ctrl+Break on Windows) reaches it directly.
fn install_signal_handler() -> Result<()> {
    ctrlc::set_handler(|| {})
        .context("failed to install signal handler")
}

/// Name of the real binary: `rtk.exe` on Windows, `rtk` elsewhere.
fn rtk_file_name() -> &'static str {
    if IS_WINDOWS { "rtk.exe" } else { "rtk" }
}

/// Directory containing the launcher executable.
fn launcher_dir(exe: &Path) -> Option<PathBuf> {
    exe.parent().map(Path::to_path_buf)
}

/// Launcher file name without its extension, e.g. `git` for `git.exe`.
fn file_stem(exe: &Path) -> Option<OsString> {
    exe.file_stem().map(OsStr::to_os_string)
}

/// Location of the real binary, one directory above the launcher folder.
fn rtk_path(launcher_dir: &Path) -> PathBuf {
    launcher_dir
        .join("..")
        .join(rtk_file_name())
}

/// Builds the argument list for rtk: the launcher stem first, then the
/// original arguments unchanged.
fn build_child_args<I>(
    stem: &OsStr,
    args: I,
) -> Vec<OsString>
    where
        I: IntoIterator<Item=OsString>,
{
    std::iter::once(stem.to_os_string())
        .chain(args)
        .collect()
}

fn path_separator(windows: bool) -> char {
    if windows { ';' } else { ':' }
}

/// Normalizes one PATH entry for comparison. On Windows this trims quotes,
/// converts `/` to `\`, and lowercases. On Unix, paths are case-sensitive
/// and only trailing slashes are removed (the root `/` is kept).
fn normalize_dir(
    entry: &str,
    windows: bool,
) -> String {
    let trimmed = entry.trim();
    let text = if windows {
        trimmed
            .trim_matches('"')
            .replace('/', "\\")
    } else {
        trimmed.to_string()
    };

    let sep = if windows { '\\' } else { '/' };
    let without_trailing = text.trim_end_matches(sep);
    let result = if without_trailing.is_empty() && !text.is_empty() {
        sep.to_string()
    } else {
        without_trailing.to_string()
    };

    if windows {
        result.to_ascii_lowercase()
    } else {
        result
    }
}

/// Returns PATH with every entry that points at `dir` removed. All other
/// entries keep their order and text, including empty entries.
fn filter_path(
    path: &OsStr,
    dir: &Path,
    windows: bool,
) -> OsString {
    let separator = path_separator(windows).to_string();
    let target = normalize_dir(&dir.to_string_lossy(), windows);
    let text = path.to_string_lossy();

    let kept: Vec<&str> = text
        .split(path_separator(windows))
        .filter(|entry| normalize_dir(entry, windows) != target)
        .collect();

    OsString::from(kept.join(separator.as_str()))
}

/// Chooses the launcher's exit code. A child exit code wins. If the child
/// was killed by a signal, the code is `128 + signal`. Otherwise it is 1.
fn exit_code_from(
    code: Option<i32>,
    signal: Option<i32>,
) -> i32 {
    match (code, signal) {
        (Some(code), _) => code,
        (None, Some(signal)) => SIGNAL_EXIT_BASE + signal,
        (None, None) => DEFAULT_FAILURE_EXIT_CODE,
    }
}

fn status_to_exit_code(status: ExitStatus) -> i32 {
    #[cfg(unix)]
    let signal = {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    };

    #[cfg(not(unix))]
    let signal = None;

    exit_code_from(status.code(), signal)
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod main_tests;
