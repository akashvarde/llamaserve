# llamaserve

Desktop launcher and monitor for a local `llama-server` (llama.cpp).
Built with Tauri v2 (Rust) + SvelteKit 3 (Svelte 5, TypeScript) + Tailwind CSS v4.

> Status: **Module 1, scaffold.** The app opens one blank window. Nothing else yet.
> The full step-by-step history is in [`docs/DEVLOG.md`](docs/DEVLOG.md).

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
├── docs/
│   └── DEVLOG.md            # every step we take, in order — update it each time
├── src/                     # FRONTEND (SvelteKit, runs inside the webview)
│   ├── app.html             # HTML shell
│   ├── app.d.ts             # global TS types
│   ├── lib/                 # shared frontend code, imported as #lib/...
│   │   └── index.ts
│   └── routes/              # pages (file-based routing)
│       ├── +layout.ts       # ssr = false → SPA mode (required by Tauri)
│       ├── +layout.svelte   # root layout, loads layout.css
│       ├── +page.svelte     # "/" — blank for now
│       └── layout.css       # Tailwind entry (@import 'tailwindcss')
├── src-tauri/               # BACKEND (Rust, the native app process)
│   ├── src/
│   │   ├── main.rs          # entry point → calls lib::run()
│   │   └── lib.rs           # Tauri builder: plugins, commands, setup
│   ├── capabilities/
│   │   └── default.json     # permissions the frontend gets (Tauri v2 security)
│   ├── icons/               # app icons (placeholder Tauri icons for now)
│   ├── build.rs
│   ├── Cargo.toml
│   └── tauri.conf.json      # window, bundle, build settings
├── static/                  # files served as-is (robots.txt)
├── vite.config.ts           # Vite + SvelteKit + Tailwind config (SvelteKit 3: no svelte.config.js)
├── package.json             # npm scripts, deps, #lib import alias, app version
└── eslint / prettier / tsconfig
```

### Where future modules will go (planned, not created yet)

Folders get created only when a module needs them.

| Layer                | Location                         | Example contents                                 |
| -------------------- | -------------------------------- | ------------------------------------------------ |
| Rust feature modules | `src-tauri/src/<feature>/mod.rs` | `config/`, `models/`, `process/`, `metrics/`     |
| Rust → UI commands   | `src-tauri/src/commands/`        | thin `#[tauri::command]` wrappers per feature    |
| UI components        | `src/lib/components/`            | app components; `ui/` holds shadcn-svelte output |
| Typed backend calls  | `src/lib/api/`                   | `invoke()` wrappers so pages never call Rust raw |
| UI state             | `src/lib/stores/`                | Svelte 5 rune-based state (`*.svelte.ts`)        |
| Tabs/pages           | `src/routes/<tab>/+page.svelte`  | dashboard, models, server, history, settings     |

## Versioning

`package.json` → `version` is the single source of truth. `tauri.conf.json` reads it via `"version": "../package.json"`.
