# Windows dev setup: from zero

One-time setup to **develop** llamaserve. People who just use the app need none of this; they get an `.exe`.
Install in this order, because some steps depend on earlier ones.

---

## 1. Microsoft C++ Build Tools

**Why:** Rust on Windows uses Microsoft's linker (`link.exe`) and the Windows SDK to turn compiled code into an `.exe`. Without these, every Rust build fails with "link.exe not found". It goes first because the Rust installer (step 3) looks for it.

**Install:**

1. Download from <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
2. Run it. In the **Workloads** tab, tick **"Desktop development with C++"**. Leave the defaults on the right; they include the MSVC compiler and the Windows SDK.
3. Install. It's several GB, so let it finish, then **reboot**.

You do **not** need the full Visual Studio IDE, only these Build Tools.

---

## 2. WebView2 Runtime

**Why:** Tauri apps don't ship a browser. The window renders the UI with Windows' built-in Edge engine (WebView2). If it's missing, the app opens blank or crashes. Normal Windows 10/11 has it, but modded or stripped Windows builds often remove it.

**Check (PowerShell):**

```powershell
Get-AppxPackage -Name "Microsoft.WebView2Runtime"
```

Also look in **Settings → Apps → Installed apps** for **"Microsoft Edge WebView2 Runtime"**.

**If it's missing:** <https://developer.microsoft.com/microsoft-edge/webview2/>. Download the **Evergreen Bootstrapper** and run it.

---

## 3. Rust (via rustup)

**Why:** the app's backend (window, process control, system stats, GPU stats) is written in Rust. `rustup` installs the compiler (`rustc`) and the build tool (`cargo`) and keeps them updated.

**Install:**

1. Download `rustup-init.exe` from <https://www.rust-lang.org/tools/install>
2. Run it and choose **1) Proceed with standard installation**. That installs the `stable-x86_64-pc-windows-msvc` toolchain, which is the right one for Tauri.
   - If it says Visual Studio / Build Tools are missing, step 1 didn't finish. Fix that first.
3. **Close and reopen** the terminal (or reboot) so `cargo` is on PATH.

**Verify:**

```powershell
rustc -V
cargo -V
```

---

## 4. Node.js (LTS, 22.17 or newer)

**Why:** the UI (SvelteKit + Tailwind) is built with Node tools. `npm` installs the frontend libraries, and Vite runs the dev server that the app window loads during development. SvelteKit 3 needs Node **22.17+**.

**Install:** <https://nodejs.org>. Download the **LTS** Windows installer (.msi) and use the defaults. You can skip the "Tools for native modules" checkbox; step 1 already covers it.

**Allow npm in PowerShell (one time):** PowerShell blocks all `.ps1` scripts by default, and `npm`/`npx` run through `npm.ps1`. Without this you get _"npm.ps1 cannot be loaded because running scripts is disabled"_.

```powershell
Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned
```

`RemoteSigned` lets local scripts run; scripts downloaded from the internet still need a signature. `CurrentUser` scope means no admin rights needed, and it only affects your account.

**Verify (new terminal):**

```powershell
node -v    # must be v22.17 or higher
npm -v
```

---

## 5. Git

**Why:** the project already has a git history (one commit per step, matching `DEVLOG.md`). Git lets you track every change, roll back mistakes, and later push to GitHub, where automated builds produce the `.exe` for users.

**Install:** <https://git-scm.com/download/win>, defaults are fine.

**Set your identity once:**

```powershell
git config --global user.name "Akash Varde"
git config --global user.email "you@example.com"
```

---

## 6. VS Code + extensions (recommended)

**Why:** you'll edit Rust, Svelte and TypeScript. These extensions give autocomplete, inline errors and formatting for each language.

**Install:** <https://code.visualstudio.com>, then add these extensions:

| Extension                 | What it's for                                  |
| ------------------------- | ---------------------------------------------- |
| rust-analyzer             | Rust autocomplete, errors, go-to-definition    |
| Svelte for VS Code        | `.svelte` file support                         |
| Tauri                     | `tauri.conf.json` autocomplete + commands      |
| Tailwind CSS IntelliSense | class-name autocomplete                        |
| Prettier                  | formatting (the project is already configured) |
| ESLint                    | lint errors inline                             |

---

## 7. Run the project

```powershell
cd D:\path\to\llamaserve
npm install            # downloads frontend libraries into node_modules (first time only)
npx tauri info         # health check: lists Build Tools, WebView2, Rust, Node. Anything red = go back to that step
npm run tauri dev      # compiles Rust + starts Vite + opens the app window
```

- The **first** `tauri dev` compiles every Rust dependency, which takes a few minutes. After that it's seconds.
- **Expected result:** one blank window titled **"llamaserve"**.
- Stop it with `Ctrl+C` in the terminal or by closing the window.

Then do DEVLOG step 1.7 (shadcn-svelte init) and log the result as step 1.8.
