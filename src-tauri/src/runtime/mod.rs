//! Finds the llama.cpp server binary inside a folder the user picked.
//!
//! Accepted, in order:
//!   1. `llama-server(.exe)`  -> run directly
//!   2. `llama(.exe)`         -> unified binary, run as `llama serve`

use serde::Serialize;
use std::env::consts::EXE_SUFFIX;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    LlamaServer,
    LlamaServe,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub folder: String,
    /// Full path of the binary, or None if the folder has neither.
    pub exe: Option<String>,
    pub kind: Option<RuntimeKind>,
}

pub fn inspect(folder: &str) -> RuntimeInfo {
    let dir = Path::new(folder);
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
            return RuntimeInfo {
                folder: folder.to_string(),
                exe: Some(path.to_string_lossy().into_owned()),
                kind: Some(kind),
            };
        }
    }

    RuntimeInfo {
        folder: folder.to_string(),
        exe: None,
        kind: None,
    }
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
        assert_eq!(inspect(&folder).kind, Some(RuntimeKind::LlamaServer));
    }

    #[test]
    fn missing_folder_does_not_panic() {
        assert!(inspect("Z:\\does\\not\\exist").exe.is_none());
    }
}
