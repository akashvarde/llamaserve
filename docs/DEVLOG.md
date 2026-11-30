# llamaserve — Dev Log

Running record of every step, in order. Each entry lists **what** we did, the **exact commands**, **why**, and the **official doc** it follows.
Rule: one entry per step, appended at the bottom. Never rewrite old entries; add a correction entry instead.

---

## Module 1: Project scaffold

**Goal:** a clean, expandable project that opens one blank app window. Nothing else.

**Stack versions at time of setup (2026-11-23):**

| Piece         | Version                   |
| ------------- | ------------------------- |
| Node.js       | 22.23 (min 22.17)         |
| SvelteKit     | 3.2                       |
| Svelte        | 5.57                      |
| Vite          | 8.3                       |
| TypeScript    | 6.0                       |
| Tailwind CSS  | 4.3 (`@tailwindcss/vite`) |
| Tauri (crate) | 2.12.7                    |
| Tauri CLI     | 2.12.6                    |
| Rust          | 1.97 (min 1.90)           |

### Step 1.1: Create the SvelteKit project (official Svelte CLI)

```bash
npx sv create llamaserve --template minimal --types ts \
  --add tailwindcss="plugins:none" sveltekit-adapter="adapter:static" prettier eslint \
  --install npm
```

- `minimal` template: no demo code.
- `--types ts`: TypeScript.
- `tailwindcss`: installs Tailwind v4 with the Vite plugin and creates `src/routes/layout.css` containing `@import 'tailwindcss';`.
- `adapter-static`: Tauri can only serve static files, with no Node server.
- `prettier` + `eslint`: formatting and linting from day one.

**Heads-up, SvelteKit 3 changes (released 2026-10-01):**

- `svelte.config.js` is **gone**. All SvelteKit config lives in `vite.config.ts` inside `sveltekit({...})`. Many tutorials, including Tauri's own SvelteKit page, still show `svelte.config.js`, so translate those to the Vite config.
- `$lib` is **gone**. It's replaced by `#lib`, a Node subpath import declared in `package.json` → `"imports"`. Write `import x from '#lib/foo.js'`.

Docs: <https://svelte.dev/docs/kit/creating-a-project> · <https://tailwindcss.com/docs/installation/framework-guides/sveltekit> · <https://svelte.dev/docs/kit/migrating-to-sveltekit-3>

### Step 1.2: Put SvelteKit in SPA mode for Tauri

Tauri's checklist: use the static adapter; prefer SPA mode without prerendering (so `load` functions run in the webview, where Tauri APIs exist); point `frontendDist` at `build/`.

`vite.config.ts`: adapter with a fallback page:

```ts
adapter: adapter({ fallback: 'index.html' });
```

`src/routes/+layout.ts`: turn off server rendering:

```ts
export const ssr = false;
```

Also added Tauri's recommended Vite dev-server settings: `clearScreen: false`, a fixed port with `strictPort: true` (5173, which must match `devUrl`), `TAURI_DEV_HOST` handling for mobile dev, and ignoring `src-tauri/**` in the file watcher.

Docs: <https://v2.tauri.app/start/frontend/sveltekit/> · <https://svelte.dev/docs/kit/single-page-apps> · <https://v2.tauri.app/start/frontend/vite/>

### Step 1.3: Add Tauri v2 to the existing project

```bash
npm install -D @tauri-apps/cli@latest
npx tauri init --ci -A llamaserve -W llamaserve -D ../build -P http://localhost:5173 \
  --before-dev-command "npm run dev" --before-build-command "npm run build"
```

This creates `src-tauri/` (Rust crate, `tauri.conf.json`, `capabilities/`, placeholder icons).
Also added `"tauri": "tauri"` to `package.json` scripts so `npm run tauri dev` works.

Docs: <https://v2.tauri.app/start/create-project/> (manual setup section)

### Step 1.4: Clean up `tauri init` defaults

| File                                   | Change                                                       | Why                                                           |
| -------------------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------- |
| `tauri.conf.json`                      | `identifier` → `com.breakingbad.llamaserve`                  | the default `com.tauri.dev` blocks bundling                   |
| `tauri.conf.json`                      | window `label: "main"`, 1200×800, min 900×600, centered      | `main` matches `capabilities/default.json`; sane desktop size |
| `tauri.conf.json`                      | removed the `android` bundle block                           | desktop-only app                                              |
| `tauri.conf.json`                      | `"version": "../package.json"`                               | one version number for the whole app                          |
| `Cargo.toml`                           | crate `app` → `llamaserve`, lib `app_lib` → `llamaserve_lib` | readable names in builds and stack traces                     |
| `Cargo.toml`                           | added `[profile.release]` size settings                      | smaller exe (Tauri's app-size guide)                          |
| `main.rs`                              | calls `llamaserve_lib::run()`                                | follows the rename                                            |
| `.prettierignore` / `eslint.config.js` | ignore `src-tauri/`                                          | the Rust side uses `cargo fmt` / `cargo clippy`               |

Docs: <https://v2.tauri.app/reference/config/> · <https://v2.tauri.app/concept/size/>

### Step 1.5: Make it blank

- `+page.svelte` contains only a comment.
- Removed the template favicon (Tauri uses `src-tauri/icons/`).
- `app.html` gets `<title>llamaserve</title>`.

### Step 1.6: Verify

```bash
npm run lint      # prettier + eslint → clean
npm run check     # svelte-check → 0 errors, 0 warnings
npm run build     # → build/index.html
npx tauri build --debug --no-bundle   # Rust compiles
```

Launched the debug binary and confirmed one blank, centered 1200×800 window titled "llamaserve" opens. (Verified on Linux with Xvfb. The first Windows run is still to do: see 1.8.)

### Step 1.7: shadcn-svelte init (PENDING, run on your PC)

This couldn't run in the build sandbox because its network blocks `shadcn-svelte.com`, which the CLI downloads the theme from. Run it once on your machine:

```powershell
npx shadcn-svelte@latest init --preset vega --base-color zinc --css src/routes/layout.css `
  --lib-alias '#lib' --components-alias '#lib/components' --utils-alias '#lib/utils' `
  --hooks-alias '#lib/hooks' --ui-alias '#lib/components/ui'
```

- **Aliases must be `#lib/...`, not the docs' `$lib/...`**, because SvelteKit 3 dropped `$lib`. Wrong aliases make components added later import paths that don't exist.
- Preset **Vega** = Lucide icons + Inter font (the classic shadcn look). You can switch any time by rerunning `init --preset <name>`. Options: Nova, Vega, Maia, Lyra, Mira, Luma, Sera, Rhea. (Tested: the CLI accepts `--preset vega` and validates the `#lib` aliases; only the theme download needs real internet.)
- It writes `components.json`, `src/lib/utils.ts`, theme CSS variables into `layout.css`, and installs `bits-ui`, `clsx`, `tailwind-merge`, `tailwind-variants`.
- No components are added yet. That happens when a module needs one.

After it finishes: `npm run check && npm run lint`, then commit as `chore: init shadcn-svelte (vega, #lib aliases)`.

Docs: <https://shadcn-svelte.com/docs/installation/sveltekit> · <https://shadcn-svelte.com/docs/cli> · SvelteKit 3 alias note: <https://github.com/huntabyte/shadcn-svelte/issues/2917>

### Step 1.8: First run on Windows (TODO)

Install the toolchain first: see [`SETUP-WINDOWS.md`](SETUP-WINDOWS.md).

```powershell
npm install
npm run tauri dev
```

Expected: one blank window titled "llamaserve". Log the result here.

---

### Step 1.9: Result of 1.8 (Windows first run)

- Blank window opened on Windows. ✅
- Hit `npm.ps1 cannot be loaded because running scripts is disabled`. Fixed with `Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned` (now in `SETUP-WINDOWS.md`).

### Step 1.10: Update to 1.7 (shadcn init is optional for now)

The UI built in Module 3 uses shadcn-svelte's **naming convention** (CSS variables `--background`, `--card`, `--primary`, … mapped to `bg-background`, `text-muted-foreground`, etc., plus the standard `cn()` helper in `src/lib/utils.ts`), but no shadcn components yet.

- So running `shadcn-svelte init` later is safe: it rewrites the colour values in `layout.css` and `utils.ts`, and every component keeps working. App helpers live in `src/lib/helpers.ts` so the overwrite can't delete them.
- After init, re-apply our dark colours (`:root` block in `layout.css`) if you want the Catapult look back.
- Run it when we first need a complex component (dialog, dropdown, combobox).

---

## Module 2: Hardware bar

**Goal:** one row of cards: CPU, RAM, GPU, VRAM, NVIDIA driver, CUDA. Anything not found shows **missing**; nothing can crash the app.

| Piece                        | Where                                              | Notes                                                                                                         |
| ---------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| CPU name, threads, total RAM | `src-tauri/src/hardware/mod.rs` via `sysinfo` 0.40 | `System::new_with_specifics` returns `Result` in 0.40, handled                                                |
| GPU name, VRAM, driver, CUDA | same file via `nvml-wrapper` 0.13                  | loads `nvml.dll` (Win) / `libnvidia-ml.so.1` (Linux) **at runtime**, so no NVIDIA = `Err` = fields stay empty |
| Command                      | `commands::get_hardware_info`                      | runs on a worker thread (NVML init is slow-ish)                                                               |
| UI                           | `src/lib/components/HardwareBar.svelte`            |                                                                                                               |

- "CUDA" = the **highest CUDA version the driver supports** (`nvmlSystemGetCudaDriverVersion`), not an installed toolkit. That's what matters for llama.cpp CUDA builds, which ship their own CUDA runtime DLLs.
- macOS / AMD / Intel GPUs show "missing" for the GPU fields (no NVML there). Can be added later as another probe.

---

## Module 3: Setup flow (Runtime → Models → Server → Run)

**Goal:** a new user follows 4 numbered steps with live status icons. Run is a **dry run**: it prints exactly what would happen and starts nothing.

### What each step does

| Step      | Page                                                                                                                                                                               | Green when                  |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| 1 Runtime | `/runtime`: add folders, the app looks for `llama-server(.exe)`, else `llama(.exe)` (run as `llama serve`). Folders without either are listed in red. Click one to make it active. | active folder has a binary  |
| 2 Models  | `/models`: model folders (recursive scan) + one table: name, file, quant (from the file name), size, ★ favorite, click to select                                                   | a scanned model is selected |
| 3 Server  | `/server`: host, port, free-text extra server args                                                                                                                                 | host set, port 1–65535      |
| 4 Run     | `/run`: model dropdown (favourites first), context size, GPU on/off, extra args, **Save preset**, preset list (click to load), **Run** → console                                   | steps 1–3 green             |

### Decisions

- **GPU toggle, no `-ngl`:** on = no flag (llama-server decides offload; current builds default `-ngl` to `auto`). Off = `--device none`, from `llama-server --help`: "comma-separated list of devices to use for offloading (none = don't offload)".
- **Context empty** = no `-c`, so the model's default applies.
- **Extra args** are split on spaces, keeping `"double quoted parts"` together, with **no backslash escaping**, so Windows paths survive (`C:\models\x.gguf`).
- **`LLAMA_ARG_*` env vars** are listed in the dry run as "will remove", so the preset is the only source of truth (the removal happens in the launch step).
- **Scan skips** `mmproj*` files and parts 2..N of split GGUFs (`-00002-of-00003`); only part 1 is listed. Duplicate paths (overlapping folders) are merged.
- **Port check:** the dry run tries to bind host:port; if it can't, it reports "already in use".

### Saving (`src-tauri/src/config/mod.rs`)

- `data/settings.json` + `data/presets.json`, plain JSON you can open and edit.
- Location: dev = `<project>/data/` (git-ignored); release = `data\` next to the `.exe`. Only if that folder isn't writable (e.g. installed in Program Files) does it fall back to the OS app-data folder. The footer of the app shows the path in use.
- **Atomic saves:** write `*.json.tmp`, flush to disk, rename over the real file.
- **Corrupt file** → renamed to `*.json.corrupt`, app starts with defaults (tested on a real launch).
- Unknown or missing fields are tolerated (`#[serde(default)]`), so old files keep loading after we add settings.
- UI saves are debounced 300 ms so typing doesn't write on every key.

### Code layout added

```
src-tauri/src/
  config/   settings + presets structs, data folder, atomic load/save
  runtime/  find llama-server / llama in a folder
  models/   recursive GGUF scan, quant + name parsing
  launch/   build args, dry-run plan (checks + command line)
  commands/ thin #[tauri::command] wrappers (all of the above)
src/lib/
  api/types.ts     TS mirrors of the Rust structs
  api/backend.ts   typed invoke() wrappers + folder picker (reads never throw)
  stores/app.svelte.ts   one app state: settings, presets, models, step statuses
  components/      HardwareBar, Stepper, common/Button, common/Panel
  utils.ts (cn) · helpers.ts (baseName, inputClass) · format.ts (formatBytes)
src/routes/
  +layout.svelte   header, hardware bar, stepper, footer
  +page.ts         "/" → redirect to /runtime
  runtime/ models/ server/ run/   one page per step
```

Dependencies added: Rust `sysinfo`, `nvml-wrapper`, `tauri-plugin-dialog`, `walkdir`, `regex`; npm `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `@lucide/svelte`, `clsx`, `tailwind-merge`. Capability `dialog:default` added (folder picker). `rust-version` raised to 1.95 (`sysinfo` 0.40 needs it).

### Verified

- `cargo test`: 15 unit tests (settings roundtrip, corrupt file, partial file, runtime detection, quant parsing, scan skips mmproj/split parts/dupes, arg splitting with Windows paths, GPU flag, `llama serve`, dry run with nothing set).
- `cargo clippy -D warnings`, `npm run lint`, `npm run check`: clean.
- Real app on Linux (Xvfb) with a fake llama folder + fake GGUFs: every page renders, statuses update, preset load changes settings and saves to disk, dry-run console shows correct command, first launch with no data folder works, corrupt settings file is backed up without a crash.
- **Not tested here:** Windows folder picker, real NVIDIA readings. First Windows run of this module should check both.

### Not done yet

Actually starting/stopping llama-server, logs, health check, live stats, mmproj pairing, GGUF header reading (params, context length).

---

## Module 4: Chat-template column on the Models page

**Goal:** show whether each GGUF has an embedded chat template, since chat breaks for every client without one.

**Where the template is applied (for the record):** server side. llama-server formats `/v1/chat/completions` messages using the template from the GGUF (`tokenizer.chat_template`), unless overridden at launch with `--chat-template NAME` or `--chat-template-file PATH`. Clients send messages, never the template. Exception: raw `/completion` takes an already-formatted prompt.

**How it's detected:** `src-tauri/src/models/gguf.rs` is a minimal GGUF v2/v3 header reader. It walks only the metadata key/value section (skipping values by seeking, never reading tensor data) and stops as soon as it finds `tokenizer.chat_template` or a named variant like `tokenizer.chat_template.tool_use`.

| Result        | Shown as       | Meaning                                                             |
| ------------- | -------------- | ------------------------------------------------------------------- |
| `Some(true)`  | ✓ yes          | template embedded                                                   |
| `Some(false)` | ✗ none (amber) | header fully read, no template: add `--chat-template` in Extra args |
| `None`        | ?              | not a readable GGUF v2/v3 (corrupt, v1, truncated)                  |

Safety: size limits on key length, KV count and array length; any read error gives `None`. Never panics.

**Not detected (on purpose):** "thinking" and "instruct". There's no standard GGUF key for thinking (only a heuristic on the template text), and `general.finetune` (Instruct/Chat) is optional and often empty.

**Verified:**

- 3 new unit tests (synthetic GGUF with/without template, garbage/truncated/empty input), 18 total.
- Real files: `ggml-vocab-llama-bpe/phi-3/qwen2.gguf` from the llama.cpp repo gave none/yes/yes, matching the official Python `gguf` reader exactly. 14 MB scanned in 0.03 s.
- To check your own models: `cd src-tauri` then `LLAMASERVE_GGUF_DIR=C:\path\to\models cargo test real_files -- --ignored --nocapture`.

---

## Module 5: Start / Stop llama-server for real

**Goal:** Start launches the actual process (no more placeholder), logs stream live, status is shown, and llama-server **always** dies with the app.

### How it works (`src-tauri/src/process/`)

| Piece                   | What it does                                                                                                                                                                                                                      |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `launch::prepare()`     | runs the same checks as the dry run and returns a `LaunchSpec` (exe, args, working dir) **only if there are zero errors**, so Start runs exactly what Check printed                                                               |
| `ServerManager::start`  | spawns llama-server with the runtime folder as the working dir (so its DLLs load), stdin closed, stdout/stderr piped, every `LLAMA_ARG_*` env var removed, and on Windows `CREATE_NO_WINDOW` (no console popup)                   |
| reader threads          | each stdout/stderr line → `server-log` event to the UI + `data/logs/llama-server.log` (fresh file per launch)                                                                                                                     |
| monitor thread          | every 250 ms checks if the process exited by itself (crash, bad args, OOM) → phase `exited` + exit code. Every ~1 s polls `GET /health`: no answer = `starting`, 503 = `loading`, 200 = `ready`                                   |
| `ServerManager::stop`   | kill + wait (reap), phase `stopped`. Safe to call any time, any number of times                                                                                                                                                   |
| `health.rs`             | tiny HTTP GET over `TcpStream`, no HTTP crate. `0.0.0.0` is polled as `127.0.0.1`                                                                                                                                                 |
| `job.rs` (Windows only) | **Job Object with `KILL_ON_JOB_CLOSE`**. The child is assigned to it, so Windows kills llama-server when llamaserve dies for any reason (normal close, crash, Task Manager). Signatures checked against `windows-sys` 0.61 source |

**Closing the app:** `lib.rs` now uses `.build()` + `.run(|_, event| …)` and calls `stop()` on `RunEvent::Exit`.

**Phases:** `stopped` → `starting` → `loading` → `ready`, or → `exited (code N)` if it dies by itself. Shown as a badge in the console header, a dot in the app header, and the Run step hint.

**UI (Run page):** **Check** = dry run (print only). **Start** = checks + launch; while running the button becomes **Stop**. The console shows the checks on top, then live output (stdout normal, stderr dimmer, llamaserve's own lines in the accent color), auto-scrolls unless you scrolled up, keeps the last 3000 lines, and has Copy command + Clear. When ready, the API URL is shown (`http://host:port/v1`).

The process module reports events through a callback (`Emit`), so it has no Tauri dependency and is tested with a fake server.

### Verified

- `cargo test`: 25 tests (24 + 1 ignored real-file test). New ones:
  - fake server goes starting → ready, stdout and stderr both captured, log file written, double start refused, **Stop kills the PID**, second stop is a no-op
  - **crash detected with exit code 3**, and you can start again after a crash
  - missing exe = error message, not a panic
  - HTTP status parsing, wildcard host mapping, nothing-listening = none
  - Ran the process tests 4× in a row: stable.
- Real app (Linux/Xvfb) with a fake `llama-server` script: Start → logs stream → **Ready**; the server saw **no `LLAMA_ARG_*`** even though the app was started with `LLAMA_ARG_CTX_SIZE` set; Stop kills it; Start again works; **closing the window (real WM_DELETE_WINDOW) exits the app and kills the server.**
- `clippy -D warnings`, `lint`, `check`: clean.

### Not verified here (first Windows run should check)

- The Windows-only code (`CREATE_NO_WINDOW`, the Job Object) couldn't be compiled here: the Windows Rust target download is blocked in the build sandbox. If `cargo build` on Windows complains in `process/job.rs`, paste the error.
- Crash-proof cleanup is **Windows only** (Job Object). On Linux/macOS a normal close stops the server, but if llamaserve itself is force-killed, llama-server can be left running. Fix later with `PR_SET_PDEATHSIG` on Linux if needed.
- Real llama-server + real GPU.

**Windows test checklist:** Start a model → wait for Ready → open `http://127.0.0.1:8080` (built-in chat) → Stop (VRAM frees in Task Manager) → Start again → close the app window → `llama-server.exe` gone from Task Manager → Start again, then end `llamaserve.exe` in Task Manager → `llama-server.exe` should disappear too (Job Object).

---

## Module 6: Peach themes, section titles, step arrows, guide panel

**Goal:** new colors without changing any elements, plus a clearer main screen.

### Themes (colors only)

- Two themes: **Peach dark** (default) and **Peach light**, inspired by the warm peach/mint reference image. Same orange accent (`#e8622f`) in both; a faint peach/mint glow behind the app; the console stays dark in both so logs are readable.
- **Sun/moon toggle** in the header. Saved in `settings.json` as `"theme": "dark" | "light"`. Anything else (including ids from the earlier 4-theme try) falls back to dark.
- How: every color is a CSS variable in `src/routes/layout.css` under `[data-theme='dark']` / `[data-theme='light']`; `src/lib/themes.ts` sets `<html data-theme>`. Components didn't change; they already used token classes (`bg-card`, `text-primary`, …).
- New tokens: `--glow` (background gradient), `--console` / `--console-foreground` (log box, same in both themes).
- Tried and dropped: Ember (red), Graphite Teal, Dusk Lavender (mockup: `mockup-themes.html`, not in the repo).

### Main screen layout

- **"System info"** title above the hardware cards, then a divider (`<hr>`), then a **"Launch llama-server in 4 steps"** section.
- **Arrows (›) between steps 1 → 2 → 3 → 4.** The stepper went from a 4-column grid to a flex row with a chevron between items.
- **"How it works" panel** (`src/lib/components/Guide.svelte`): 4 short steps plus where to point apps (`http://127.0.0.1:8080/v1`, built-in chat at `:8080`). Has an ✕ to dismiss; a **"How it works"** link next to the section title brings it back. Saved as `"guideDismissed"` in settings.

### Verified

Real app (Linux/Xvfb): both themes render on every page, the toggle saves the choice, an old saved theme id falls back to dark, the guide dismisses/re-opens and remembers it, arrows show between steps. `lint`, `check`, `clippy -D warnings`, 24 Rust tests: clean.

---

## Module 7: 3 steps (Server = settings + launch), live status in the step bar, light-theme cleanup

**Goal:** fewer steps, no fake "done" ticks, and no way for a new user to miss the launch settings.

### Step bar: Runtime › Models › Server

- **Server and Run merged into step 3, "Server"** (`/server`). The old `/run` page moved there; the old server fields (host, port, extra server args) are a **collapsible row at the top** (`ServerSettingsRow.svelte`): collapsed it shows `Server · applies to all presets · 127.0.0.1:8080 · Edit`. Below it, unchanged: launch settings, presets, Start/Stop/Check, console.
- **Step 3 card shows the real server state** (no more green tick while the server is off) and has controls outside the card link:

| State                     | Card shows                                           | Buttons                                                                                  |
| ------------------------- | ---------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Steps 1–2 not done        | amber "Finish steps 1–2"                             | none (nothing to click that does nothing)                                                |
| Host/port invalid         | amber "Check host / port"                            | none                                                                                     |
| Ready, **never launched** | grey "Offline"                                       | **Set up ›** → opens the Server page, so the first launch happens there                  |
| Ready, launched before    | grey "Offline" (red "Exited (code N)" after a crash) | **⚙** + **▶ Start**: starts with the last settings and jumps to the Server page for logs |
| Starting / loading        | amber, pulsing                                       | **⚙** + **■ Stop**                                                                       |
| Online                    | green "Online :8080"                                 | **⚙** + **■ Stop**                                                                       |

- "Launched before" = new setting `launchedOnce`, set after the first successful start.
- Every card highlights on hover and shows a **›**, so it's clear the card opens a page. Cards stay two lines (no third "Settings" line).

### Look

- **Peach light:** orange tints replaced by neutral grey (guide panel, active step, active runtime row, selected model row) via new tokens `--highlight` / `--highlight-border`. Peach dark keeps its orange tint (same tokens, orange values). Solid accents (Start button, Active badge, links) stay orange in both.
- Section titles ("System info", "Launch llama-server in 3 steps") are **bold**.

### Guide text (rewritten)

1 Runtime: select your llama.cpp folder, or download from `github.com/ggml-org/llama.cpp` (Releases). 2 Models: any local GGUF model (more formats coming soon), auto-scan, add folders anytime. 3 Server: port + args, model + launch settings, Start, presets, console. Help: akashvarde2@gmail.com.

- The llama.cpp link opens in the default browser via the official **opener plugin** (`tauri-plugin-opener` + `@tauri-apps/plugin-opener`, capability `opener:default`, which allows http/https/mailto). The email is plain selectable text, on purpose, with no mail link.

### Verified (real app, Linux/Xvfb, fake llama-server)

Fresh settings → card says **Set up ›** → opens the Server page → Start there → card turns **Online :8099** with ⚙ + Stop, `launchedOnce` saved → Stop from the card → card shows ⚙ + **Start** → Start clicked while on the Runtime page → jumps to the Server page, goes Online. Server row collapses/expands. Both themes checked. `lint`, `check`, `clippy -D warnings`, 24 Rust tests: clean.

---

## Module 8: Vision (mmproj) and chat-template options

**Where these settings live (for the record):** both are **llama-server launch flags (server side)**, but they depend on the **model**, so they sit in **Launch settings** and are saved **per preset**, not in the "Server · applies to all presets" row.

- `--mmproj <file>` gives the server image input. Clients just send images in normal OpenAI-style chat messages (`image_url`); without the flag, images don't work no matter what the client sends.
- Chat template: the server formats every chat request with it (GGUF default, or `--chat-template <text>` / `--chat-template-file <file>`).
- **System prompt is client side:** each app sends its own `{"role":"system"}` message per request; the template only decides how it's formatted. The current llama-server README lists no flag that sets a system prompt, so llamaserve doesn't have one.

### What was added

| Field          | UI                                                                                                                                 | Flag                                              |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| `mmproj`       | path box + Browse (.gguf) + ✕; if the selected model's folder has `mmproj*.gguf`, a one-click **"Use mmproj-….gguf"** chip appears | `--mmproj <path>` (empty = off)                   |
| `templateMode` | **From model** \| **Text** \| **File**                                                                                             | none / `--chat-template` / `--chat-template-file` |
| `templateText` | textarea: built-in name (`chatml`, `llama3`, `gemma`…) or full Jinja                                                               | `--chat-template <text>`                          |
| `templateFile` | path box + Browse (.jinja/.j2/.txt)                                                                                                | `--chat-template-file <path>`                     |

- Saved in `settings.json` (`run.*`) and in each preset. Old presets without these fields load fine (defaults: no mmproj, From model). The preset list shows "· vision" / "· custom template" tags.
- Scanner: models now carry `mmprojCandidates`, the `mmproj*.gguf` files in the **same folder** (subfolders don't pair).
- **Checks (dry run + Start):** mmproj set but missing = error; Text mode with an empty box = error; File mode with no file or a missing file = error; "From model" on a GGUF with **no embedded template** = warning (the header is read with the Module 4 reader). The Server page shows the same warning under Chat template.

### Fix: /health probe

The probe read 64 bytes and hung up, so the server got "connection reset by peer" (seen as a traceback from the fake server in the console). It now reads the whole tiny reply until the server closes it, capped at 8 KB.

### Verified

- 2 new Rust tests (flags for mmproj / text / file / none; missing files are errors), 26 total.
- Real app: suggestion chip fills the mmproj path → Text "chatml" → Save preset → Start. The process received `-m … -c 8192 --mmproj …/mmproj-BF16.gguf --chat-template chatml --host 127.0.0.1 --port 8099 --jinja`; the preset saved both fields; one-click Start from the step bar after a restart reused them; no connection-reset noise in the log.

---

## Module 9: Auto-open the built-in chat, clickable "Online" link, bordered settings button

- **Auto-open:** when the server turns **Ready**, llamaserve opens llama-server's built-in chat (`http://<host>:<port>`, with `0.0.0.0` mapped to `127.0.0.1`) in the default browser, via the opener plugin. Checkbox in the Server row: "Open the built-in chat in my browser when the server is ready" (on by default). Stored as `noAutoOpenChat` (inverted on purpose, so old settings files without the field mean "on"). It fires only on the transition to Ready, not again while the server keeps running.
- **Step 3 card when online:** "● Online :4444 ↗" is underlined and clickable and opens the chat in the browser. The rest of the card still links to the Server page; the card was restructured so the button isn't nested inside a link.
- **Console header:** the URL is clickable too (`http://127.0.0.1:4444 ↗` · API: /v1).
- **⚙ settings button** in the step card is now a bordered button (secondary style), not a bare icon.

**Verified (real app, fake llama-server, fake `xdg-open` that records URLs):** Start → Ready → `http://127.0.0.1:4444` opened automatically; clicking "Online :4444" opened it again; unticking the checkbox saved `noAutoOpenChat: true`; Stop + Start → nothing opened. `lint`, `check`, `clippy -D warnings`: clean.

---

## Module 10: Windows release pipeline, license

- **License:** Apache-2.0. Added `LICENSE` (official text) and `NOTICE`; `license` + `repository` fields in `package.json` and `Cargo.toml`. The installer shows the license page (`bundle.licenseFile`).
- **Bundle:** `targets: ["nsis"]` (was `"all"`, which also built an MSI we don't need). NSIS `installMode: currentUser` → installs to `%LOCALAPPDATA%\llamaserve`, no admin prompt. Publisher, copyright, homepage set.
- **Data folder for installed builds:** if `uninstall.exe` sits next to the exe, settings go to `%APPDATA%\com.breakingbad.llamaserve` instead of the install folder. Reason (checked in Tauri's `installer.nsi`): the uninstaller only removes the files it installed plus `$APPDATA\<identifier>` when "Delete the application data" is ticked, so data inside the install folder would be left behind and the checkbox would do nothing. The portable exe keeps `data\` next to itself.
- **`.github/workflows/release.yml`:** on a `v*` tag (or manual run): `windows-latest`, Node LTS, Rust stable + cache, `npm ci`, `tauri-apps/tauri-action@v1` → **draft** release with the setup.exe, then the bare exe is uploaded as `…_x64-portable.exe`. Fails early if the tag ≠ `package.json` version.
- **`docs/RELEASING.md`:** one-time GitHub settings, release steps, data-folder table, code-signing plan (SignPath Foundation first, Certum as fallback; Azure Artifact Signing isn't open to individuals in India).
- **Cleanup:** removed the leftover `src/routes/run/` page (Run was merged into Server in Module 7).

**Verified:** `cargo clippy -D warnings`, `cargo test`, `npm run check`, `npm run lint`, `npm run build` on Linux. The Windows build itself runs only in CI (no Windows toolchain here); first real check is the v0.1.0 workflow run.

---

## Module 11: App icon, setup guide popup, renames

- **Icon:** the llama-under-the-cloche icon in every size Tauri needs (`src-tauri/icons/`, made with `tauri icon` from `docs/brand/llamaserve-icon-1024.png`), in the header (replacing the orange dot) and as the webview favicon (`static/llamaserve-icon.svg`). `build.rs` now reruns when `icons/` changes, because the window/taskbar icon is baked in at compile time and `tauri dev` would otherwise keep the old one.
- **Setup guide (`SetupGuide.svelte`)**, a popup opened from the header **Guide** button (left of the theme toggle) and by itself on the very first launch only. Screens:
  - **Welcome:** logo, what llamaserve is, what it gives you, **Get started**.
  - **1 · llama.cpp:** "I already have it" or "I need to install it". Install = a button to llama.cpp's official install page plus a GPU tip, then **Select the folder where you installed llama.cpp** (checked right away).
  - **2 · Models:** "I have GGUF files" or "I need a model". Need = a table of starter GGUFs by machine (8 GB RAM CPU → Qwen3.5 2B; 16 GB RAM CPU → Gemma 4 E2B/E4B; 8 GB VRAM → Gemma 4 E4B; 12–16 GB VRAM → Gemma 4 12B), linking to the Hugging Face model pages, with the row that fits this PC highlighted. Then **Select the folder that contains your model (GGUF) files**; found models show in the same table as the Models page (`ModelTable.svelte`, shared).
  - **3 · Launch:** model, port (1122 suggested on first run), GPU toggle, open-chat checkbox → **Save settings & launch**.
  - **Saved:** "Preset saved · launching" with the preset card and live status, then **Go to the Launch page**.
  - The guide never downloads or installs anything. The starter list lives in `src/lib/recommendations.ts`.
- Replaced the old inline "How it works" panel (`Guide.svelte`, removed).
- **Renames (labels only, routes unchanged):** step 1 "Runtime" → **llama.cpp**, step 3 "Server" → **Launch**.
- Dropped the GitHub Pages website for now (app code only).

### Title bar merged into the header

- **Windows:** native title bar off via `src-tauri/tauri.windows.conf.json` (`decorations: false`; Tauri merges this file only when building for Windows). Our header is the title bar: drag to move, double-click to maximize, and `WindowControls.svelte` adds minimize / maximize-restore / close at the right (close hover is Windows red). Window shadow and resize edges stay on (Tauri default).
- **macOS:** `tauri.macos.conf.json` sets `titleBarStyle: "Overlay"` + `hiddenTitle`, so the native traffic lights sit inside our header (left padding leaves room for them).
- **Linux:** unchanged, native title bar. No Linux config file, nothing to break.
- The header is sticky, so the buttons never scroll away, and the setup guide's overlay starts below it so the window can still be moved or closed while the guide is open.
- New Rust command `get_platform` (`std::env::consts::OS`) tells the UI which style to use. Capability adds `core:window:allow-start-dragging`, `allow-minimize`, `allow-toggle-maximize`, `allow-close`, `allow-is-maximized`.

---

## Module 12: llama.cpp already on this PC (PATH runtimes) + build numbers

- **A runtime can now be a command name** (`llama-server` or `llama`) as well as a folder. Entries without a path separator are commands; old settings (all folders) load unchanged.
- **Detection = just try it:** `<name> --version`, hidden window on Windows, 4 s timeout. If it runs, it's installed. No PATH scanning or environment variables: the OS resolves the name the same way a terminal does (llama.app's script in WindowsApps, winget, Homebrew…).
- **Build numbers:** every runtime, folder or command, is probed once with `--version`; the build (e.g. `b9204`) shows on the llama.cpp page, in the step 1 card and in the Check/Start output (`Runtime: llama (on PATH) · b9204`).
- **"Found llama.cpp on this PC · Use this"** row (`FoundRuntimes.svelte`) on the llama.cpp page and in step 1 of the setup guide. One click adds it and makes it active; nothing is added without a click.
- **Launch pipeline:** command runtimes run by name with no working dir (`LaunchSpec.cwd` is now optional); folder runtimes still run inside their folder. Arguments are unchanged: `llama-server …` or `llama serve …`.
- New Rust command `find_installed_runtimes`; `RuntimeInfo` gained `source` (`folder` | `path`) and `version`.
- Tests: command vs folder, missing command = not found, version-line parsing, probing a real program. 30 Rust tests pass.

### Help us improve + What's new

- Header **Help us improve** button (left of Guide) opens `HelpPanel.svelte`: a short "we need your help" note, **Report an issue** (GitHub new-issue page, or Email: copies the address, no mail-app opener), **Star llamaserve on GitHub**, and **What's new**.
- What's new is feature-level notes per version in `src/lib/whatsNew.ts` (write them for users, not as a commit log). Nothing is collected or sent.

---

## Quick fixes before the NVIDIA-first release

- **Help panel: Known issues.** Plain-language list in `src/lib/knownIssues.ts` (NVIDIA-only GPU detection, GPU-off default, can't see CUDA/Vulkan/CPU yet + the cudart trap, mmproj mismatch caught only at launch, `mtp-` helper files in the model list, no live graphs, unsigned exe, no Win11 snap menu, macOS/Linux not released). Remove entries as they get fixed.
- **Hardware bar:** GPU/VRAM/Driver show "Not detected · NVIDIA only for now" instead of a warning-coloured "missing"; CUDA shows "Not used · needs an NVIDIA GPU". Hardware is now loaded once into the store (`app.hardware`) and shared by the bar and the guide.
- **GPU default:** with no NVIDIA GPU detected, the GPU switch starts off until the first launch (integrated graphics are slower with it on); after that the user's choice always stands. A hint under the switch (Launch page and guide) explains it.
- **Build number parsing** matches current llama.cpp output: `version: 1.1.0 (build 9204, commit …)` → `b9204`.

### Verified against real llama.cpp (built from source, commit 9a278b0)

Raw commands: `llama-server --version`, `llama --version`, `llama version`, `llama serve --version` all print the version; `llama-server --list-devices` and `llama serve --list-devices` work; `llama --list-devices` is an error (`unknown command`), so device checks must use `llama serve --list-devices`.

`cargo test e2e -- --ignored --nocapture --test-threads=1` with `LLAMASERVE_E2E_BIN`, `LLAMASERVE_E2E_MODEL`, `LLAMASERVE_E2E_MODEL_NOTPL` set (see `src-tauri/src/e2e_tests.rs`): **60/60 checks pass** — folder/PATH detection for both binaries, versions, real launches (folder llama-server, folder llama serve, PATH llama-server, PATH llama serve) reaching Ready with `/health` 200 and a real `/v1/chat/completions` reply, stop freeing the port, GPU off (`--device none`), Text and File chat templates, template warning, port-in-use and removed-command errors.

### Quick fix: chat template is one optional file

- Dropped the From model / Text / File switch. **Chat template** is now one optional `.jinja` path: empty = template inside the GGUF (no flag), set = `--chat-template-file`.
- Why Text went: with Jinja on (llama-server default) `--chat-template gemma` is treated as the template itself, so every prompt became the literal word `gemma` (checked with `/apply-template`). Built-in names only work with `--no-jinja`, and the `gemma` one is the old Gemma 2/3 format anyway. Power users can still put `--no-jinja --chat-template <name>` in Extra args.
- The guide shows the same field under the model picker, only when the selected GGUF has no template.
- Removed `templateMode` / `templateText` (settings, presets, RunRequest). Unreleased, so no migration.

### Quick add: Last launched bar

- `settings.lastLaunch` (Rust `LastLaunch`): name, model, port and run settings of the last launch that reached **Ready**. Written in `#onServerState` (or right after `startServer` if a tiny model is already Ready); a launch that exits before Ready is dropped.
- Name = the preset whose settings match exactly, else the model name.
- `LastLaunchBar.svelte` as its own **Last launched** section in the layout, between System info and the 3 steps (visible on every tab), only once `lastLaunch` exists. Click = `loadLastLaunch()` (model, run settings, port into the form). Start = load + `start()`. Running: shows "Running · port N" and Stop; starting: spinner + Stop.
- Presets panel hint: "Save a configuration to quick launch it later."
