# llamaserve

Desktop launcher and monitor for a local `llama-server` (llama.cpp).
Built with Tauri v2 (Rust) + SvelteKit 3 (Svelte 5, TypeScript) + Tailwind CSS v4.

**License:** [Apache-2.0](LICENSE)

## Download (Windows)

Grab the latest from **[Releases](https://github.com/akashvarde/llamaserve/releases/latest)**:

| File                                | What it is                                                                                    |
| ----------------------------------- | --------------------------------------------------------------------------------------------- |
| `llamaserve_<ver>_x64-setup.exe`    | Installer. Per-user, no admin needed. Settings live in `%APPDATA%\com.breakingbad.llamaserve` |
| `llamaserve_<ver>_x64-portable.exe` | Single exe, no install. Settings live in a `data\` folder next to it                          |

You also need llama.cpp's `llama-server`: <https://github.com/ggml-org/llama.cpp/releases>.

> **"Windows protected your PC"?** Builds aren't code-signed yet, so SmartScreen warns about any new exe.
> Click **More info → Run anyway**. Every release is built by GitHub Actions from this repo ([workflow](.github/workflows/release.yml)).

> Status: **Module 10.** Hardware bar, 3-step flow (Runtime → Models → Server) with live server status and one-click Start/Stop in the step bar, chat-template detection, vision (mmproj), presets, real Start/Stop with live logs, Peach dark/light themes. llama-server is always stopped when the app closes. Windows release pipeline, setup guide.
> The full step-by-step history is in [`docs/DEVLOG.md`](docs/DEVLOG.md). Setting up from zero on Windows: [`docs/SETUP-WINDOWS.md`](docs/SETUP-WINDOWS.md).

## Prerequisites (Windows)

| Tool                      | Version    | Notes                                            |
| ------------------------- | ---------- | ------------------------------------------------ |
| Node.js                   | **22.17+** | SvelteKit 3 minimum                              |
| Rust (via `rustup`)       | 1.90+      | MSVC toolchain (`stable-x86_64-pc-windows-msvc`) |
| Microsoft C++ Build Tools | latest     | Workload: "Desktop development with C++"         |
| WebView2                  | —          | Already on Windows 10 (1803+) and 11             |

Official guide: <https://v2.tauri.app/start/prerequisites/>

## Run

```powershell
npm install
npm run tauri dev      # dev window with hot reload
npm run tauri build    # release build + installers (src-tauri/target/release/bundle)
```

## Scripts

| Command                                        | What it does                                  |
| ---------------------------------------------- | --------------------------------------------- |
| `npm run tauri dev`                            | Starts Vite (port 5173) and opens the app     |
| `npm run tauri build`                          | Production build of frontend + Rust + bundles |
| `npm run dev`                                  | Frontend only, in a browser (no Rust)         |
| `npm run check`                                | Svelte + TypeScript type check                |
| `npm run lint`                                 | Prettier check + ESLint                       |
| `npm run format`                               | Prettier write                                |
| `cargo fmt` / `cargo clippy` (in `src-tauri/`) | Rust format / lint                            |

## Project map

```
llamaserve/
├── .github/workflows/       # release.yml (Windows build → draft Release)
├── data/                    # settings.json + presets.json (dev only, git-ignored)
├── docs/
│   ├── DEVLOG.md            # every step we take, in order
│   ├── RELEASING.md         # how to cut a release, signing plan
│   └── SETUP-WINDOWS.md     # dev toolchain from zero
├── src/                     # FRONTEND (SvelteKit, runs inside the webview)
│   ├── app.html
│   ├── lib/                 # shared code, imported as #lib/...
│   │   ├── api/             # types.ts (mirrors Rust structs), backend.ts + hardware.ts (invoke wrappers)
│   │   ├── stores/          # app.svelte.ts: one app state + step statuses
│   │   ├── components/      # HardwareBar, Stepper, SetupGuide, ModelTable, ThemePicker, ServerSettingsRow, common/ (Button, Panel)
│   │   ├── recommendations.ts # starter GGUFs shown in the setup guide
│   │   ├── utils.ts         # cn() (shadcn standard)
│   │   ├── helpers.ts       # baseName, inputClass
│   │   └── format.ts        # formatBytes
│   └── routes/              # one folder per page
│       ├── +layout.svelte   # header, hardware bar, stepper, footer
│       ├── +layout.ts       # ssr = false (SPA mode, required by Tauri)
│       ├── +page.ts         # "/" → /runtime
│       ├── layout.css       # Tailwind + theme tokens (shadcn naming)
│       └── runtime/ models/ server/   # one page per step: llama.cpp, Models, Launch (settings + presets + console)
├── src-tauri/               # BACKEND (Rust)
│   ├── src/
│   │   ├── main.rs          # entry → lib::run()
│   │   ├── lib.rs           # Tauri builder: plugins, state, command list
│   │   ├── commands/        # thin #[tauri::command] wrappers
│   │   ├── config/          # settings/presets, data folder, atomic save
│   │   ├── hardware/        # CPU/RAM (sysinfo), NVIDIA (NVML, runtime-loaded)
│   │   ├── runtime/         # find llama-server / llama in a folder
│   │   ├── models/          # recursive GGUF scan
│   │   ├── launch/          # checks + args builder (dry run and real start share it)
│   │   └── process/         # start/stop llama-server, logs, /health, Windows job object
│   ├── capabilities/default.json   # frontend permissions (core, dialog, opener)
│   ├── Cargo.toml
│   └── tauri.conf.json
├── LICENSE / NOTICE         # Apache-2.0
├── vite.config.ts           # Vite + SvelteKit + Tailwind (SvelteKit 3: no svelte.config.js)
└── package.json             # scripts, deps, #lib alias, app version
```

### Rules of thumb

| Adding…                      | Goes in                                                                                           |
| ---------------------------- | ------------------------------------------------------------------------------------------------- |
| Rust logic for a new feature | `src-tauri/src/<feature>/mod.rs` (with unit tests at the bottom)                                  |
| Something the UI calls       | a thin wrapper in `commands/mod.rs` + register it in `lib.rs` + a typed wrapper in `src/lib/api/` |
| App state / persistence      | a method on the store in `src/lib/stores/app.svelte.ts`                                           |
| A new page                   | `src/routes/<name>/+page.svelte`                                                                  |

Rust tests: `cd src-tauri && cargo test`.

## Versioning

`package.json` → `version` is the app version. `tauri.conf.json` reads it via `"version": "../package.json"`. Keep `src-tauri/Cargo.toml` in step. Releases: [`docs/RELEASING.md`](docs/RELEASING.md).
