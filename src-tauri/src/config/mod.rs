//! Settings + presets, stored as plain JSON in a portable `data/` folder.
//!
//! - Dev build: `<project>/data/`
//! - Installed build (an `uninstall.exe` sits next to the .exe): the OS app-data dir
//!   (`%APPDATA%\com.breakingbad.llamaserve` on Windows), so updates never touch it and
//!   the uninstaller's "Delete the application data" box really removes it.
//! - Portable build (bare .exe): `<folder of the .exe>/data/`. Falls back to the OS
//!   app-data dir if that folder isn't writable.
//!
//! Saves are atomic (write temp file -> rename over the real one), so a crash
//! mid-save can't leave a half-written file. A file that fails to parse is renamed
//! to `*.corrupt` and the app starts with defaults instead of crashing.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub const SETTINGS_FILE: &str = "settings.json";
pub const PRESETS_FILE: &str = "presets.json";

// ---------- data shapes (mirrored in src/lib/api/types.ts) ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Folders that contain a llama-server / llama binary.
    pub runtimes: Vec<String>,
    pub active_runtime: Option<String>,
    /// Folders scanned (recursively) for .gguf files.
    pub model_dirs: Vec<String>,
    /// Full paths of favorited models.
    pub favorites: Vec<String>,
    pub selected_model: Option<String>,
    pub server: ServerSettings,
    pub run: RunSettings,
    /// UI color theme: "dark" or "light" (Peach). Anything else = dark.
    pub theme: String,
    /// The "how it works" panel was closed by the user.
    pub guide_dismissed: bool,
    /// Set after the first successful start; the step bar then offers one-click Start.
    pub launched_once: bool,
    /// Open llama-server's built-in chat in the browser when the server becomes ready.
    /// Stored inverted so a missing field (old settings files) means "on".
    pub no_auto_open_chat: bool,
    /// Settings of the last launch that reached Ready (the "Last launched" bar).
    pub last_launch: Option<LastLaunch>,
}

/// What the "Last launched" bar shows and restores: model, port and run settings.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LastLaunch {
    /// Matching preset's name, else the model's name.
    pub name: String,
    pub model: String,
    pub port: u16,
    pub ctx_size: Option<u32>,
    pub gpu: bool,
    pub extra_args: String,
    pub mmproj: String,
    pub template_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
    pub extra_args: String,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 8080,
            extra_args: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunSettings {
    /// None = don't pass `-c`, let llama-server use the model's default.
    pub ctx_size: Option<u32>,
    pub gpu: bool,
    pub extra_args: String,
    /// Vision projector file -> `--mmproj`. Empty = off.
    pub mmproj: String,
    /// `--chat-template-file` path (.jinja). Empty = template embedded in the GGUF.
    pub template_file: String,
}

impl Default for RunSettings {
    fn default() -> Self {
        Self {
            ctx_size: None,
            gpu: true,
            extra_args: String::new(),
            mmproj: String::new(),
            template_file: String::new(),
        }
    }
}

/// A saved "model + run settings" combo for one-click launching.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub model: String,
    #[serde(default)]
    pub ctx_size: Option<u32>,
    #[serde(default = "default_true")]
    pub gpu: bool,
    #[serde(default)]
    pub extra_args: String,
    #[serde(default)]
    pub mmproj: String,
    #[serde(default)]
    pub template_file: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetsFile {
    pub presets: Vec<Preset>,
}

// ---------- data folder ----------

/// Resolved once at startup and stored as Tauri managed state.
pub struct DataDir(pub PathBuf);

impl DataDir {
    pub fn resolve(app: &AppHandle) -> Self {
        let fallback = app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir().join("llamaserve"));

        let preferred = if cfg!(debug_assertions) {
            // <project>/src-tauri -> <project>/data
            let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
            manifest.parent().unwrap_or(manifest).join("data")
        } else {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."));
            if exe_dir.join("uninstall.exe").exists() {
                // Installed via the setup.exe -> keep data out of the install folder.
                if is_writable(&fallback) {
                    return Self(fallback);
                }
            }
            exe_dir.join("data")
        };

        if is_writable(&preferred) {
            return Self(preferred);
        }

        log::warn!(
            "data folder {} not writable, using {}",
            preferred.display(),
            fallback.display()
        );
        Self(fallback)
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

fn is_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    let ok = fs::write(&probe, b"ok").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

// ---------- load / save ----------

/// Missing file -> defaults. Unreadable/corrupt file -> renamed to `.corrupt`, defaults.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return T::default(),
        Err(e) => {
            log::error!("could not read {}: {e}", path.display());
            return T::default();
        }
    };

    match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            let backup = path.with_extension("json.corrupt");
            log::error!(
                "{} is corrupt ({e}); moved to {}",
                path.display(),
                backup.display()
            );
            let _ = fs::rename(path, &backup);
            T::default()
        }
    }
}

/// Atomic save: write `<file>.tmp`, flush to disk, then rename over `<file>`.
pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("llamaserve-test-{name}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn missing_file_gives_defaults() {
        let d = temp_dir("missing");
        let s: Settings = load(&d.join("nope.json"));
        assert_eq!(s.server.port, 8080);
        assert!(s.run.gpu);
    }

    #[test]
    fn save_then_load_roundtrip() {
        let d = temp_dir("roundtrip");
        let p = d.join(SETTINGS_FILE);
        let mut s = Settings::default();
        s.model_dirs.push("D:\\models".into());
        s.server.port = 9000;
        save(&p, &s).unwrap();
        let back: Settings = load(&p);
        assert_eq!(back.server.port, 9000);
        assert_eq!(back.model_dirs, vec!["D:\\models".to_string()]);
        assert!(!p.with_extension("json.tmp").exists());
    }

    #[test]
    fn corrupt_file_is_backed_up_and_defaults_used() {
        let d = temp_dir("corrupt");
        let p = d.join(SETTINGS_FILE);
        fs::write(&p, "{ not json").unwrap();
        let s: Settings = load(&p);
        assert_eq!(s.server.port, 8080);
        assert!(p.with_extension("json.corrupt").exists());
        assert!(!p.exists());
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated() {
        let d = temp_dir("partial");
        let p = d.join(SETTINGS_FILE);
        fs::write(&p, r#"{"server":{"port":1234},"someFutureField":true}"#).unwrap();
        let s: Settings = load(&p);
        assert_eq!(s.server.port, 1234);
        assert_eq!(s.server.host, "127.0.0.1");
    }
}
