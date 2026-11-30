//! Thin `#[tauri::command]` wrappers. Logic lives in the feature modules;
//! this layer only moves blocking work off the UI thread and maps errors to strings.
//! Frontend wrappers: src/lib/api/*.ts

use crate::config::{self, DataDir, PRESETS_FILE, Preset, PresetsFile, SETTINGS_FILE, Settings};
use crate::hardware::{self, HardwareInfo};
use crate::launch::{self, RunPlan, RunRequest};
use crate::models::{self, ModelFile};
use crate::process::{ServerManager, ServerState};
use crate::runtime::{self, RuntimeInfo};
use serde::Serialize;
use tauri::State;

/// Runs blocking work on a worker thread. If that thread dies, returns `fallback`.
async fn blocking<T: Send + 'static>(fallback: T, f: impl FnOnce() -> T + Send + 'static) -> T {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .unwrap_or_else(|e| {
            log::error!("worker thread failed: {e}");
            fallback
        })
}

// ---------- hardware ----------

#[tauri::command]
pub async fn get_hardware_info() -> HardwareInfo {
    blocking(HardwareInfo::default(), hardware::collect).await
}

// ---------- settings / presets ----------

/// "windows" | "macos" | "linux" — lets the UI pick the right window-controls style.
#[tauri::command]
pub fn get_platform() -> &'static str {
    std::env::consts::OS
}

#[tauri::command]
pub fn get_data_dir(data: State<'_, DataDir>) -> String {
    data.0.to_string_lossy().into_owned()
}

/// Opens the data folder in the file manager (Explorer / Finder / ...).
#[tauri::command]
pub fn open_data_dir(app: tauri::AppHandle, data: State<'_, DataDir>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_path(data.0.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_settings(data: State<'_, DataDir>) -> Settings {
    config::load(&data.file(SETTINGS_FILE))
}

#[tauri::command]
pub fn save_settings(data: State<'_, DataDir>, settings: Settings) -> Result<(), String> {
    config::save(&data.file(SETTINGS_FILE), &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_presets(data: State<'_, DataDir>) -> Vec<Preset> {
    config::load::<PresetsFile>(&data.file(PRESETS_FILE)).presets
}

#[tauri::command]
pub fn save_presets(data: State<'_, DataDir>, presets: Vec<Preset>) -> Result<(), String> {
    config::save(&data.file(PRESETS_FILE), &PresetsFile { presets }).map_err(|e| e.to_string())
}

// ---------- runtime / models / run ----------

#[tauri::command]
pub fn inspect_runtime(folder: String) -> RuntimeInfo {
    runtime::inspect(&folder)
}

/// `llama-server` / `llama` commands that already run on this machine (on PATH).
#[tauri::command]
pub fn find_installed_runtimes() -> Vec<RuntimeInfo> {
    runtime::find_installed()
}

#[tauri::command]
pub async fn scan_models(dirs: Vec<String>) -> Vec<ModelFile> {
    blocking(Vec::new(), move || models::scan(&dirs)).await
}

#[tauri::command]
pub async fn plan_run(request: RunRequest) -> RunPlan {
    let fallback = RunPlan {
        ok: false,
        command: None,
        lines: Vec::new(),
    };
    blocking(fallback, move || launch::plan(&request)).await
}

// ---------- server process ----------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartResult {
    /// The same checks as the dry run, so the UI can show why a start was refused.
    pub plan: RunPlan,
    pub state: ServerState,
    pub error: Option<String>,
}

/// Runs all checks, then starts llama-server if they pass.
#[tauri::command]
pub async fn start_server(
    manager: State<'_, ServerManager>,
    data: State<'_, DataDir>,
    request: RunRequest,
) -> Result<StartResult, String> {
    let m = manager.inner().clone();
    let log_path = data.0.join("logs").join("llama-server.log");
    let fallback = StartResult {
        plan: RunPlan {
            ok: false,
            command: None,
            lines: Vec::new(),
        },
        state: m.state(),
        error: Some("Internal error while starting.".into()),
    };
    Ok(blocking(fallback, move || {
        let (plan, spec) = launch::prepare(&request);
        let Some(spec) = spec else {
            return StartResult {
                plan,
                state: m.state(),
                error: Some("Fix the problems above first.".into()),
            };
        };
        match m.start(&spec, &log_path) {
            Ok(state) => StartResult {
                plan,
                state,
                error: None,
            },
            Err(e) => StartResult {
                plan,
                state: m.state(),
                error: Some(e),
            },
        }
    })
    .await)
}

#[tauri::command]
pub async fn stop_server(manager: State<'_, ServerManager>) -> Result<ServerState, String> {
    let m = manager.inner().clone();
    let fallback = m.state();
    Ok(blocking(fallback, move || m.stop()).await)
}

#[tauri::command]
pub fn get_server_state(manager: State<'_, ServerManager>) -> ServerState {
    manager.state()
}
