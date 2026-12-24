# DroidFoundry — Environment Report

**Date:** 2026-12-24  
**Host:** Windows 11 x64 (10.0.22621)

---

## Hardware

| Component | Specification |
|---|---|
| CPU | Intel Core i5-6500T @ 2.50 GHz, 4 cores / 4 threads |
| RAM | 16 GB (15.9 GB available to OS) |
| GPU | Intel HD Graphics 530 (integrated) |
| Disk (C:) | ~147 GB used, ~26 GB free |
| Disk (G:) | Working directory host (extensive space) |
| Virtualization | Hardware Hypervisor Present = True |

## Installed Development Tools

| Tool | Path / Version | Status |
|---|---|---|
| Node.js | `C:\Program Files\nodejs\node.exe` | ✅ |
| pnpm | `C:\Program Files\nodejs\pnpm.ps1` | ✅ |
| Java 17 | `C:\Program Files\Common Files\Oracle\Java\javapath\java.exe` (17.0.20 LTS) | ✅ |
| Android Studio | `C:\Program Files\Android\Android Studio` | ✅ |
| Android SDK | `C:\Users\wbkardo-pc1\AppData\Local\Android\Sdk` | ✅ |
| ADB | `C:\Users\wbkardo-pc1\AppData\Local\Android\Sdk\platform-tools\adb.exe` | ✅ |
| Rust / cargo | — | ❌ Not installed |
| scrcpy | — | ❌ Not installed |
| Maestro CLI | — | ❌ Not installed |

## Android SDK Components

- `build-tools` — present
- `cmdline-tools` — present
- `emulator` — present
- `platforms` — present
- `platform-tools` — present (ADB)
- `skins`, `fonts`, `licenses`, `sources` — present

## Existing AVDs

None. AVD directory `C:\Users\wbkardo-pc1\.android\avd` exists but contains no device definitions.

## Environment Variables

- `ANDROID_HOME` — not set
- `ANDROID_SDK_ROOT` — not set
- `ANDROID_AVD_HOME` — not set

## WebView2

Present (standard on Windows 11; Tauri runtime requirement).

## Notes

- The host has sufficient RAM (16 GB) for a single x86_64 emulator.
- i5-6500T is a T-series (25 W) chip — sustained multi-core performance will be limited; concurrent multi-emulator use is not recommended.
- G: drive is the project location and has adequate space for build artifacts.
