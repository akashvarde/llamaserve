//! Finds the llama.cpp server binary for a runtime entry.
//!
//! A runtime entry is either:
//!   - a folder the user picked (contains a path separator), or
//!   - a bare command name, `llama-server` or `llama`, that runs from any terminal (on PATH).
//!
//! Inside a folder, accepted in order:
//!   1. `llama-server(.exe)`  -> run directly
//!   2. `llama(.exe)`         -> unified binary, run as `llama serve`
//!
//! Every found binary is probed once with `--version` (prints and exits, loads nothing)
//! to confirm it runs and to read its build number.

use serde::Serialize;
use std::env::consts::EXE_SUFFIX;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    LlamaServer,
    LlamaServe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeSource {
    /// A folder the user picked.
    Folder,
    /// A command found on PATH (no folder).
    Path,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    /// The runtime entry as saved in settings: a folder path or a command name.
    pub folder: String,
    pub source: RuntimeSource,
    /// Program to run: full path (folder) or command name (PATH). None if not found.
    pub exe: Option<String>,
    pub kind: Option<RuntimeKind>,
    /// Build reported by `--version`, e.g. "b9204". None if it couldn't be read.
    pub version: Option<String>,
}

/// Command names we look for on PATH, in order.
pub const PATH_COMMANDS: [&str; 2] = ["llama-server", "llama"];

/// True for a bare command name (no path separators), false for a folder.
pub fn is_command(entry: &str) -> bool {
    !entry.is_empty() && !entry.contains(['/', '\\'])
}

fn kind_of(name: &str) -> RuntimeKind {
    if name.trim_end_matches(EXE_SUFFIX) == "llama" {
        RuntimeKind::LlamaServe
    } else {
        RuntimeKind::LlamaServer
    }
}

pub fn inspect(entry: &str) -> RuntimeInfo {
    if is_command(entry) {
        return inspect_command(entry);
    }
    let dir = Path::new(entry);
    let candidates = [
        (
            format!("llama-server{EXE_SUFFIX}"),
            RuntimeKind::LlamaServer,
        ),
        (format!("llama{EXE_SUFFIX}"), RuntimeKind::LlamaServe),
    ];
    for (file, kind) in candidates {
        let path = dir.join(&file);
        if path.is_file() {
            let exe = path.to_string_lossy().into_owned();
            let version = probe(&exe).flatten();
            return RuntimeInfo {
                folder: entry.to_string(),
                source: RuntimeSource::Folder,
                exe: Some(exe),
                kind: Some(kind),
                version,
            };
        }
    }
    RuntimeInfo {
        folder: entry.to_string(),
        source: RuntimeSource::Folder,
        exe: None,
        kind: None,
        version: None,
    }
}

fn inspect_command(name: &str) -> RuntimeInfo {
    let ran = probe(name);
    RuntimeInfo {
        folder: name.to_string(),
        source: RuntimeSource::Path,
        exe: ran.as_ref().map(|_| name.to_string()),
        kind: ran.as_ref().map(|_| kind_of(name)),
        version: ran.flatten(),
    }
}

/// `llama-server` / `llama` commands that run on this machine (on PATH).
pub fn find_installed() -> Vec<RuntimeInfo> {
    PATH_COMMANDS
        .iter()
        .map(|n| inspect_command(n))
        .filter(|i| i.exe.is_some())
        .collect()
}

const PROBE_TIMEOUT: Duration = Duration::from_secs(4);

/// Runs `<program> --version`, hidden, with a timeout.
/// `None` = it did not run. `Some(version)` = it ran (version may be unreadable).
fn probe(program: &str) -> Option<Option<String>> {
    let mut cmd = Command::new(program);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().ok()?;

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < PROBE_TIMEOUT => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                // Hung or unreadable: it exists and started, but we can't trust it to print a version.
                let _ = child.kill();
                let _ = child.wait();
                return Some(None);
            }
        }
    }
    // `--version` output is a few lines, well under the pipe buffer, so reading after exit is safe.
    let mut text = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut text);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut text);
    }
    Some(parse_version(&text))
}

/// Pulls the build out of `--version` output.
///   current: "version: 1.2.0 (build 9204, commit ab12cd3)" -> "b9204"
///   older:   "version: 9204 (ab12cd3)"                     -> "b9204"
///   no build number (e.g. "(build 0, …)" from a local build)  -> the version, "1.2.0"
pub fn parse_version(text: &str) -> Option<String> {
    if let Some(i) = text.find("(build ") {
        let digits: String = text[i + "(build ".len()..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !digits.trim_start_matches('0').is_empty() {
            return Some(format!("b{digits}"));
        }
    }
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        let Some(i) = lower.find("version") else {
            continue;
        };
        let rest = line[i + "version".len()..].trim_start_matches([':', ' ', '\t']);
        let token: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '(')
            .collect();
        if token.is_empty() {
            continue;
        }
        return Some(if token.chars().all(|c| c.is_ascii_digit()) {
            format!("b{token}")
        } else {
            token
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn detects_server_then_unified_then_nothing() {
        let d = std::env::temp_dir().join("llamaserve-test-runtime");
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let folder = d.to_string_lossy().into_owned();

        assert!(inspect(&folder).exe.is_none());

        fs::write(d.join(format!("llama{EXE_SUFFIX}")), b"").unwrap();
        assert_eq!(inspect(&folder).kind, Some(RuntimeKind::LlamaServe));

        fs::write(d.join(format!("llama-server{EXE_SUFFIX}")), b"").unwrap();
        let info = inspect(&folder);
        assert_eq!(info.kind, Some(RuntimeKind::LlamaServer));
        assert_eq!(info.source, RuntimeSource::Folder);
    }

    #[test]
    fn missing_folder_does_not_panic() {
        assert!(inspect("Z:\\does\\not\\exist").exe.is_none());
    }

    #[test]
    fn command_vs_folder() {
        assert!(is_command("llama-server"));
        assert!(is_command("llama"));
        assert!(!is_command("C:\\llama.cpp"));
        assert!(!is_command("/usr/local/bin"));
        assert!(!is_command(""));
        assert_eq!(kind_of("llama"), RuntimeKind::LlamaServe);
        assert_eq!(kind_of("llama-server"), RuntimeKind::LlamaServer);
    }

    #[test]
    fn missing_command_is_not_found() {
        let info = inspect("llamaserve-no-such-command-xyz");
        assert_eq!(info.source, RuntimeSource::Path);
        assert!(info.exe.is_none());
        assert!(info.kind.is_none());
    }

    #[test]
    fn reads_version_lines() {
        assert_eq!(
            parse_version("version: 9204 (ab12cd3)\nbuilt with MSVC"),
            Some("b9204".into())
        );
        assert_eq!(
            parse_version("load_backend: ...\nversion: b9859"),
            Some("b9859".into())
        );
        assert_eq!(parse_version("llama version 0.14.1"), Some("0.14.1".into()));
        // Current format (common/build-info.cpp.in): version, then build number and commit.
        assert_eq!(
            parse_version(
                "version: 1.2.0 (build 9204, commit ab12cd3)\nbuilt with GNU 13.3.0 for x86_64"
            ),
            Some("b9204".into())
        );
        // Local builds without git history report build 0: fall back to the version.
        assert_eq!(
            parse_version("version: 1.2.0-dev (build 0, commit unknown)"),
            Some("1.2.0-dev".into())
        );
        assert_eq!(parse_version("nothing useful here"), None);
    }

    #[cfg(unix)]
    #[test]
    fn probes_a_real_program() {
        // `sh` exists everywhere on unix; it runs, so it counts as found (version may be unreadable).
        assert!(probe("sh").is_some());
        assert!(probe("llamaserve-no-such-command-xyz").is_none());
    }
}
