# Releasing llamaserve

## One-time setup (GitHub)

1. **Actions permissions:** Settings → Actions → General → Workflow permissions → **Read and write** (the release workflow creates releases).
2. **About box** (repo front page, gear icon): topics such as `llama-cpp`, `llama-server`, `gguf`, `tauri`, `local-llm`.

## Cutting a release

```powershell
# 1. bump the version in BOTH files (same number)
#    package.json         "version": "0.2.0"
#    src-tauri/Cargo.toml version = "0.2.0"
# 2. commit, then tag and push the tag
git commit -am "release: v0.2.0"
git push
git tag v0.2.0
git push origin v0.2.0
```

3. Actions → **release** runs on `windows-latest` (about 10–15 min the first time, faster after the Rust cache warms up). It fails early if the tag doesn't match `package.json`.
4. Releases → open the **draft** → check it has both files:
   - `llamaserve_0.2.0_x64-setup.exe` (NSIS installer, per-user)
   - `llamaserve_0.2.0_x64-portable.exe` (bare exe)
5. Download the setup.exe, install it, click through SmartScreen, smoke-test (runtime → model → Start → chat opens → close app → `llama-server` is gone from Task Manager).
6. Edit the notes if needed → **Publish release**.

If a build is broken: delete the draft and the tag (`git push --delete origin v0.2.0; git tag -d v0.2.0`), fix, tag again.

## Where settings go

| Build                 | Data folder                                            |
| --------------------- | ------------------------------------------------------ |
| `npm run tauri dev`   | `<project>/data/`                                      |
| Installed (setup.exe) | `data\` next to `llamaserve.exe` in the install folder |
| Portable exe          | `data\` next to the exe                                |

Both builds keep everything in one folder. If that folder isn't writable, the app falls back to `%APPDATA%\com.breakingbad.llamaserve\`. The installer is per-user, so its default folder (`%LOCALAPPDATA%\llamaserve`) is writable; it also installs WebView2 if it's missing, which the portable exe can't do. Tauri's uninstaller removes the files it installed and doesn't wipe the whole install folder, so `data\` should survive an uninstall (check this on the first release).

## Code signing plan

Unsigned exes trigger SmartScreen ("Windows protected your PC → More info → Run anyway"). Options checked in Nov 2026:

| Option                                               | Cost                | Fit for us                                                                                                                                                                                                                     |
| ---------------------------------------------------- | ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **SignPath Foundation** (<https://signpath.org>)     | free for OSS        | **Plan A.** Needs an OSI license (Apache-2.0 ✓), builds from CI (✓ this workflow), MFA on GitHub, and an existing release, so we ship v0.2.0 unsigned first, then apply. The certificate's publisher is "SignPath Foundation". |
| **Certum Open Source Code Signing** (Asseco, Poland) | paid, cheapest tier | **Plan B.** Issued to an individual; the certificate name starts with "Open Source Developer". Cloud (SimplySign) or card version.                                                                                             |
| Azure Artifact Signing                               | pay-as-you-go       | Not available to us: individual developers must be in the US or Canada.                                                                                                                                                        |
| Commercial OV/EV certs (DigiCert, Sectigo, …)        | $$$ per year        | Overkill for now.                                                                                                                                                                                                              |

Notes:

- Signing alone doesn't instantly remove SmartScreen for a brand-new certificate; reputation builds up with downloads. It still beats unsigned: the warning shows a real publisher name instead of "Unknown publisher".
- Once a cert is in place, Tauri signs both the app exe and the installer via `bundle.windows.signCommand` (SignPath/Certum cloud) or `certificateThumbprint`. That's a follow-up module.
- macOS (later): unsigned apps hit Gatekeeper; proper signing + notarization needs an Apple Developer account ($99/yr).
