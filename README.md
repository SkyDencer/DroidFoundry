# 🏭 DroidFoundry

**Windows-first Android Emulator Management, Automation, MCP & Agentic Testing Platform**

`Rust Core` · `TypeScript MCP` · `Tauri Desktop` · `Local-first` · `Evidence-driven`

> A unified local control plane for Android development and testing. DroidFoundry manages
> Android emulators, orchestrates ADB, runs deterministic E2E tests with Maestro, captures
> diagnostics, and exposes controlled capabilities to AI agents through the Model Context
> Protocol (MCP). It is not a replacement for Android Studio, the SDK, ADB or Maestro — it
> is the orchestration, safety, observability and automation layer that unifies them.

---

## ✨ Capabilities

- **Environment discovery** — detects Android SDK, ADB, JDK, Node, Rust and installed tools
- **Emulator lifecycle** — create, start, stop, restart and reset AVDs with boot-readiness detection
- **Device management** — explicit device identity, no silent physical-device fallback
- **APK management** — install, launch, terminate and inspect applications
- **UI automation** — semantic element interaction (accessibility tree) with coordinate fallback
- **Maestro E2E** — deterministic YAML test flows with structured reports, screenshots and recording
- **Observability** — screenshots, logcat, scrcpy recording, crash diagnostics
- **MCP server** — 18 structured tools for AI agents (Hermes, Claude, Cursor, any MCP client)
- **Safety engine** — fail-closed operation classification; destructive ops require device-scoped approval
- **Desktop app** — Tauri + React dashboard: device manager, job center, logs, settings

## 🏗️ Architecture

Three independently-testable layers, connected by a versioned IPC contract:

```
                AI AGENTS (MCP clients)
                          │
                MCP SERVER (TypeScript/Node)
                          │
                VERSIONED CORE API (JSON-line IPC)
                          │
                     RUST CORE
                          │
        +-----------------+------------------+
   Device Manager    Job Scheduler      Safety Engine
        |                 |                  |
        +-----------------+------------------+
                          │
                  PLATFORM ADAPTERS
        +-----------------+------------------+
        ADB            Maestro            scrcpy
        +-----------------+------------------+
                          │
                 ANDROID EMULATORS

        TAURI DESKTOP (React/TypeScript) ──► Rust commands ──► RUST CORE
```

| Layer | Owner | Responsibility |
|---|---|---|
| **Rust Core** | Authoritative | Device state, emulator/process/job lifecycle, safety, config |
| **TypeScript MCP** | Integrations | Agent-facing tools, adapters, schema validation |
| **Tauri Desktop** | UI shell | Dashboard and settings, typed commands, no shell exposure |

## 🚀 Getting Started

> **Windows 10/11 x64** is the primary platform. No WSL, no Docker, no cloud.

### Prerequisites

| Tool | Checked by |
|---|---|
| Android SDK + ADB + Emulator | `droidfoundry doctor` |
| Java 17+ (Maestro & avdmanager) | `droidfoundry doctor` |
| Node.js LTS (MCP server) | `droidfoundry doctor` |

```powershell
droidfoundry doctor
# ✓ Android SDK: C:\Users\you\AppData\Local\Android\Sdk
# ✓ ADB binary:  ...\platform-tools\adb.exe
# ✓ Java: 17.0.20 LTS   ·   Node: v24.15.0
# All checks passed.
```

### Build from source

```bash
# Rust core + CLI + tests
cargo build --workspace
cargo test          # 102/102

# MCP server
cd apps/mcp-server && npm install && npm test

# Desktop app
cd apps/desktop && npm install
npx tauri build --bundles msi
```

### Use the CLI

```bash
droidfoundry emulators list
droidfoundry emulators start Pixel_9_API_35
droidfoundry devices list
droidfoundry apps launch <serial> com.android.settings
droidfoundry maestro run examples/maestro-flows/df-smoke.yaml
droidfoundry mcp config
```

### Connect an AI agent (MCP)

```json
{
  "mcpServers": {
    "droidfoundry": {
      "command": "node",
      "args": ["apps/mcp-server/dist/index.js", "--transport", "stdio"]
    }
  }
}
```

## 🧪 Quality

Everything is **evidence-driven** — no capability is claimed without a test that actually ran.

| Suite | Result |
|---|---|
| `cargo test` (14 crates) | ✅ **102/102 passing** |
| `cargo fmt --check` + `cargo build --workspace` | ✅ clean |
| MCP handshake test | ✅ 3/3 PASS |
| **Live E2E** — real emulator + Maestro | ✅ **6/6 steps, exit 0** |
| Tauri MSI build | ✅ 2.9 MB artifact verified |

**Live re-verification (2026-12-26):** on a fresh cold boot, `devices list` / `emulators list` /
`apps launch` all green against `emulator-5554`, and `maestro test df-smoke.yaml` completed all 6
steps (launch → assert "Settings" → tap "Network & internet" → assert "Internet" → tap "Internet" →
assert "T-Mobile").

## ⚠️ Known Limitations

Honesty over hype — these are real, tracked and documented:

- **Multi-emulator reliability** is *architected* but **not yet tested** — only one emulator is guaranteed in the initial release.
- **Tauri MSI clean-install on a 2nd machine** — the MSI builds and verifies here, but first-run on a pristine Windows host is still open.
- **GitHub CI** — the PAT lacks `workflow` scope, so Actions don't run on the remote (all local gates are green).
- **Physical-device access** is disabled by default (safety policy).

## 🗺️ Roadmap

- [x] Phases 0–10 — Rust core, domain, ADB, emulator, apps, Maestro, observability
- [x] Phases 11–13 — MCP server, CLI, Tauri scaffold
- [x] Phases 14–16 — integration, reliability, packaging, docs
- [ ] Multi-emulator — tested concurrency & resource pressure
- [ ] Linux/macOS — behind the platform-adapter boundary

## 🔒 Security

- **Local-first, no telemetry, no cloud account.** All primary capabilities work offline.
- **Safety engine is fail-closed** — a missing/ambiguous device identity stops execution; destructive ops require explicit device-scoped approval.
- **No arbitrary shell execution** is exposed to the frontend or MCP.

See [`docs/security/THREAT_MODEL.md`](docs/security/THREAT_MODEL.md) and [`SECURITY.md`](SECURITY.md).

## 📚 Documentation

| Doc | Contents |
|---|---|
| [SYSTEM_OVERVIEW.md](docs/architecture/SYSTEM_OVERVIEW.md) | High-level design |
| [CORE_API.md](docs/architecture/CORE_API.md) | IPC contract |
| [THREAT_MODEL.md](docs/security/THREAT_MODEL.md) | Threat model |
| [SETUP.md](docs/development/SETUP.md) | Environment setup |
| [STATUS.md](docs/project/STATUS.md) | Live project status |
| [PLAN.md](PLAN.md) · [TASKS.md](TASKS.md) · [ROADMAP.md](ROADMAP.md) | Plan, lanes, roadmap |

---

**Built with ❤️ on Windows · Rust + TypeScript + Tauri** · *© DroidFoundry — [MIT License](LICENSE)*
