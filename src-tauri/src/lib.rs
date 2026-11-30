mod commands;
mod config;
mod hardware;
mod launch;
mod models;
mod process;
mod runtime;

#[cfg(test)]
mod e2e_tests;

use std::sync::Arc;
use tauri::{Emitter, Manager, RunEvent};

use process::{Emit, Event, ServerManager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let data_dir = config::DataDir::resolve(app.handle());
            log::info!("data folder: {}", data_dir.0.display());
            app.manage(data_dir);

            // Process events -> frontend events ("server-log", "server-state").
            let handle = app.handle().clone();
            let emit: Emit = Arc::new(move |event| {
                let result = match event {
                    Event::Log(line) => handle.emit("server-log", line),
                    Event::State(state) => handle.emit("server-state", state),
                };
                if let Err(e) = result {
                    log::warn!("emit failed: {e}");
                }
            });
            app.manage(ServerManager::new(emit));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_hardware_info,
            commands::get_data_dir,
            commands::open_data_dir,
            commands::get_platform,
            commands::load_settings,
            commands::save_settings,
            commands::load_presets,
            commands::save_presets,
            commands::inspect_runtime,
            commands::find_installed_runtimes,
            commands::scan_models,
            commands::plan_run,
            commands::start_server,
            commands::stop_server,
            commands::get_server_state,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        // App is closing: never leave llama-server running (and holding VRAM).
        if let RunEvent::Exit = event
            && let Some(manager) = handle.try_state::<ServerManager>()
        {
            manager.stop();
        }
    });
}
