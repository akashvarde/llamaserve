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

```powershell
npm install
npm run tauri dev
```

Expected: one blank window titled "llamaserve". Log the result here.

---
