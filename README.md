<p align="center">
  <img src="docs/brand/llamaserve-icon.svg" width="112" alt="llamaserve icon" />
</p>

<h1 align="center">llamaserve</h1>

<p align="center">
  A desktop launcher for <b>llama.cpp</b>'s <code>llama-server</code>.<br />
  Pick your llama.cpp, pick a GGUF, launch, and chat. No long commands, no raw-control trade-off.
</p>

<p align="center">
  <a href="https://github.com/akashvarde/llamaserve/releases/latest"><b>Download for Windows</b></a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#your-data-is-portable">Your data</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="LICENSE">Apache-2.0</a>
</p>

<p align="center">
  <img src="docs/media/llamaserve-v0.2.0.gif" width="860" alt="llamaserve v0.2.0: setup guide, launch, chat, and the dashboard" />
</p>

## What is it?

[llama.cpp](https://github.com/ggml-org/llama.cpp) runs large language models on your own computer, and `llama-server` is its built-in server with a chat page and an OpenAI-compatible API. It's fast and powerful, but you drive it with long command lines.

llamaserve puts a desktop app on top of it:

- **For beginners:** a 3-step setup guide gets you from nothing to a running model, and the chat opens in your browser.
- **For developers:** every llama-server flag is still there, and you save your setups as presets instead of retyping commands.
- **For tinkerers and researchers:** manage many models, several llama.cpp builds and many experiment presets from one place.

llamaserve doesn't bundle or download llama.cpp or models. It uses the llama.cpp you install and the GGUF files you already have, and it always shows the exact command it runs.

## Features

|                          |                                                                                                                                                          |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Setup guide**          | Opens on first launch: Runtime → Models → Launch. It finds llama.cpp if it's already on your PC and suggests models that fit your hardware.              |
| **Last launched**        | Your last working setup sits at the top of the app: start or stop it in one click.                                                                       |
| **Presets**              | Save model + settings + launch args together, and load them in one click.                                                                                |
| **Model library**        | Every `.gguf` in your folders (subfolders included), with quantization, size, and whether it has a chat template. Star your favourites.                  |
| **Runtimes**             | Add several llama.cpp builds (CUDA, Vulkan, CPU, different versions) and switch between them. Installs on your `PATH` are found automatically.           |
| **Launch settings**      | Context size, GPU on/off, vision projector (mmproj), chat template file, and any other llama-server flag.                                                |
| **Checks before launch** | Missing files, a busy port or a model without a chat template are caught before the server starts. **Check** does a dry run and shows the exact command. |
| **Live console**         | Server output and status (starting, loading, ready) as it happens, with a copy button for the command.                                                   |
| **Hardware panel**       | CPU, RAM, GPU, VRAM, NVIDIA driver and CUDA version.                                                                                                     |
| **Clean shutdown**       | Closing llamaserve always stops llama-server, so a model never stays stuck in memory.                                                                    |
| **Portable data**        | Settings, presets and logs live in one `data` folder next to the app.                                                                                    |
| **Help panel**           | Report an issue, see known issues, and see what's new, inside the app.                                                                                   |

## Install

### 1. Download llamaserve

From the **[latest release](https://github.com/akashvarde/llamaserve/releases/latest)**, pick one:

| File                                    | Best for                                                                                                                                                         |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `llamaserve_<version>_x64-setup.exe`    | **Most people.** Installs for your user only (no admin), adds a Start menu entry and an uninstaller, and installs Microsoft WebView2 if your PC doesn't have it. |
| `llamaserve_<version>_x64-portable.exe` | **No install.** Put it in its own folder and run it. Good for locked-down PCs or a USB drive.                                                                    |

Both keep everything in a `data` folder next to `llamaserve.exe`, see [Your data is portable](#your-data-is-portable).

> **"Windows protected your PC"?** llamaserve isn't code-signed yet, so Windows warns about it like any new app.
> Click **More info → Run anyway**. Every release is built by GitHub Actions from this repo's public source ([workflow](.github/workflows/release.yml)).

### 2. Install llama.cpp

llamaserve needs `llama-server` (or the newer all-in-one `llama`). Any of these work:

```powershell
winget install llama.cpp
```

```powershell
irm https://llama.app/install.ps1 | iex
```

Or download a build from the [llama.cpp releases](https://github.com/ggml-org/llama.cpp/releases) and unzip it into a folder. More options: [llama.cpp install guide](https://github.com/ggml-org/llama.cpp/blob/master/docs/install.md).

> **NVIDIA GPU?** For the CUDA build, download **both** zips from the releases page (the CUDA build and the matching `cudart` zip) and put them in the same folder. Without the `cudart` files it quietly runs on the CPU.

### 3. Get a model

llamaserve runs **GGUF** files: one model in one file. Download one from [Hugging Face](https://huggingface.co/models?library=gguf). The setup guide suggests a few that fit your RAM or VRAM (Gemma, Qwen). A `Q4_K_M` quant is a good start.

Put your GGUFs in one folder, for example `D:\LLM-Models`. Subfolders are fine.

## Quick start

1. **Open llamaserve.** The setup guide opens on first launch. You can reopen it any time from **Guide** in the top bar.
2. **Runtime:** if llama.cpp is already on your PC you'll see **Found llama.cpp on this PC**, so click **Use this**. Otherwise pick **I already have it** and select the folder with `llama-server.exe`, or **I need to install it** for the official links.
3. **Models:** select your models folder, then click the model you want to run.
4. **Launch:** check the port (any free number works) and the GPU switch, then click **Save settings & launch**.
5. **Chat:** when the model is ready, llama-server's chat page opens in your browser. The same address is also an OpenAI-compatible API at `http://127.0.0.1:<port>/v1`.

That first setup is saved as a preset. Next time, click **Start** in **Last launched**.

## Using the dashboard

The top of the app is the same on every tab:

- **System info:** your CPU, RAM, GPU, VRAM, driver and CUDA.
- **Last launched:** the last setup that started successfully. Click it to load it into the Launch tab, click **Start** to load it and launch, or click **Stop** while it runs.
- **Launch llama-server in 3 steps:** the **Runtime**, **Models** and **Launch** tabs, with a check mark when each is ready.

### Runtime tab

Add folders that contain `llama-server.exe` (or `llama.exe`) and click one to make it active. Installs on your `PATH` show up under **Found llama.cpp on this PC**. The version of each build is shown, so you can keep a CUDA and a Vulkan build side by side.

### Models tab

Add one or more folders. Every `.gguf` inside them is listed with its quantization, size and chat-template status. Star a model to keep it at the top. Vision projector files (`mmproj-*.gguf`) aren't listed as models.

### Launch tab

| Setting             | What it does                                                                                                                                                                                              |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Server** (Edit)   | Host, port and extra server flags. These apply to every preset. Turn off "open the chat in my browser" here if you only use the API.                                                                      |
| **Model**           | The GGUF to load.                                                                                                                                                                                         |
| **Context size**    | How many tokens the model keeps in mind. Empty uses the model's default.                                                                                                                                  |
| **GPU**             | On: llama-server decides how much of the model to put on the GPU. Off: CPU only (`--device none`).                                                                                                        |
| **Vision (mmproj)** | For vision models: the `mmproj` file from the same model folder. Matching files are suggested.                                                                                                            |
| **Chat template**   | Leave empty to use the template inside the model. If a model has none, llamaserve warns you. Pick the `chat_template.jinja` from the original model's Hugging Face page (sent as `--chat-template-file`). |
| **Launch args**     | Any other llama-server flags, for example `--temp 0.7 --top-k 40`. Saved with the preset.                                                                                                                 |

**Save preset** stores all of it. **Check** runs every check and shows the exact command without starting anything. **Start** launches, and the console below shows what happens.

## Your data is portable

Everything llamaserve remembers lives in **one folder**, next to `llamaserve.exe`:

```
llamaserve\
├── llamaserve.exe
└── data\
    ├── settings.json    runtimes, model folders, server and launch settings, theme
    ├── presets.json     your presets
    └── logs\            llama-server.log
```

The footer of the app shows where this folder is ("Your data: …"), and clicking it opens the folder.

| You want to…                          | Do this                                                                                        |
| ------------------------------------- | ---------------------------------------------------------------------------------------------- |
| **Back up** your setup                | Copy the `data` folder.                                                                        |
| **Move** to another PC or a USB drive | Portable: copy the whole `llamaserve` folder. Installer: install there, then copy `data` over. |
| **Update** llamaserve                 | Install the new version, or replace the portable exe. `data` isn't touched.                    |
| **Start fresh**                       | Close llamaserve, delete `data`, open it again. The setup guide comes back.                    |

Where the folder is:

| Build     | Folder                                                                            |
| --------- | --------------------------------------------------------------------------------- |
| Installer | `%LOCALAPPDATA%\llamaserve\data` (or inside the folder you chose when installing) |
| Portable  | `data` next to the exe, wherever you put it                                       |

If that folder can't be written to (for example if you installed into `C:\Program Files`), llamaserve falls back to `%APPDATA%\com.breakingbad.llamaserve`. Uninstalling keeps your `data` folder, so delete it by hand if you want it gone.

Your models and llama.cpp stay where you put them. llamaserve only stores their paths.

## FAQ

**Is anything sent to the internet?**
No. llamaserve talks to llama-server on your machine (`127.0.0.1` by default). It only opens web pages when you click a link (llama.cpp releases, Hugging Face, GitHub).

**The replies are garbage or repeat forever.**
The model probably has no chat template (the Models tab shows **none**). Pick a `chat_template.jinja` from the original model's Hugging Face page under **Chat template**, or use a different GGUF. Base models (without `instruct` or `it` in the name) aren't made for chat.

**My GPU shows "Not detected".**
GPU details currently come from NVIDIA's driver only. AMD and Intel GPUs aren't shown yet, but llama.cpp's Vulkan build can still use them: turn the **GPU** switch on.

**It's slow even though I have an NVIDIA GPU.**
Check that your llama.cpp build is the CUDA one _and_ that the `cudart` files are in the same folder, and that the **GPU** switch is on. The console shows how many layers were put on the GPU.

**"Port already in use".**
Another llama-server (or another app) is using that port. Stop it, or pick another port under **Server → Edit**.

**The app doesn't open on an older Windows 10 PC.**
The portable exe needs Microsoft WebView2. Use the installer (it adds WebView2 for you) or install the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

**Mac or Linux?**
Not released yet. llamaserve is built with Tauri, so those builds are planned. If you build it yourself on macOS or Linux, please tell us how it goes.

More in the app: **Help us improve → Known issues**.

## Build from source

You need Node.js 22.17+, Rust (MSVC toolchain on Windows) and the Tauri prerequisites for your OS (<https://v2.tauri.app/start/prerequisites/>).

```powershell
npm install
npm run tauri dev      # dev window with hot reload
npm run tauri build    # release build
```

Setting up the toolchain from zero on Windows: [`docs/SETUP-WINDOWS.md`](docs/SETUP-WINDOWS.md). The project layout, scripts and conventions are in [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md), the release process is in [`docs/RELEASING.md`](docs/RELEASING.md), and every build step is logged in [`docs/DEVLOG.md`](docs/DEVLOG.md).

## Contributing

Bug reports and ideas are welcome: [open an issue](https://github.com/akashvarde/llamaserve/issues/new) or use **Help us improve** in the app. Testers on macOS and Linux are especially welcome.

If llamaserve is useful to you, a ⭐ helps others find it.

## Credits

Built on [llama.cpp](https://github.com/ggml-org/llama.cpp) and [Tauri](https://tauri.app). Inspired by [Catapult](https://github.com/pwilkin/catapult) and the official llama.cpp app.

## License

[Apache-2.0](LICENSE) © Akash Varde. See [NOTICE](NOTICE).
