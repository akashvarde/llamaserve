# Changelog

All notable changes to llamaserve. Versions follow [semver](https://semver.org) (0.x: new features bump the middle number).

## [0.2.0] - 2026-11-30

First release with Windows builds.

### Added

- Windows installer (per-user, no admin, installs WebView2 if missing) and portable exe, built by GitHub Actions.
- Setup guide that opens on first launch: Runtime → Models → Launch, ends by saving a first preset and launching.
- Finds llama.cpp on your `PATH` (`llama-server` or `llama`) and shows each runtime's version.
- Model suggestions in the guide based on your RAM / VRAM (Gemma 4, Qwen 3.5).
- **Last launched** section: one-click Start / Stop of the last setup that reached Ready.
- **Chat template** field: pick a `.jinja` file (`--chat-template-file`) when a model has none; a warning shows when it's missing.
- **Launch args** hint, and a hint in Presets.
- **Help** panel: report an issue (GitHub or email), known issues, Star on GitHub, what's new.
- Footer shows where your data lives; click to open the folder.
- App icon, custom title bar on Windows, overlay title bar on macOS. Opens maximized, light theme by default.

### Changed

- Installed and portable builds both keep `data\` (settings, presets, logs) next to `llamaserve.exe`.
- Chat template is one optional file field (the "Text" mode is gone: llama-server's Jinja engine treated a name like `gemma` as the template itself).
- "Extra args" is now "Launch args". UI wording uses tabs and sections, not pages.
- Hardware panel says "Not detected" / "Not used" without extra notes.

### Fixed

- GPU switch starts off when no NVIDIA GPU is found (before the first launch), and its hint follows the switch.

## [0.1.0] - 2026-11

First public version (source only).

- GGUF model discovery from your own folders, favourites, chat-template detection.
- llama.cpp runtime selection.
- Presets for model settings and launch arguments.
- Vision models (mmproj).
- Portable workspace: settings and presets in one folder.
- Hardware dashboard: CPU, RAM, GPU, VRAM, NVIDIA driver, CUDA.
- Live server console; llama-server stops when the app closes.

[0.2.0]: https://github.com/akashvarde/llamaserve/releases/tag/v0.2.0
