# DroidFoundry

**Windows-first Android Emulator Management, Automation, MCP and Agentic Testing Platform**

> Rust Core · TypeScript MCP · Tauri Desktop · Local-first · Evidence-driven

---

## What is DroidFoundry?

DroidFoundry is a unified local control plane for Android development and testing. It manages Android emulators, orchestrates ADB, runs deterministic E2E tests with Maestro, captures diagnostics, and exposes controlled capabilities to AI agents through the Model Context Protocol (MCP).

It is not a replacement for Android Studio, the Android SDK, ADB, or Maestro. It is the orchestration, safety, observability, and automation layer that unifies them into a coherent system.

## Core Capabilities

- **Environment discovery** — detects Android SDK, ADB, JDK, Node, Rust, and installed tools
- **Emulator lifecycle** — create, start, stop, restart, and reset AVDs with boot-readiness detection
- **Device management** — explicit device identity, no silent physical-device fallback
- **APK management** — install, launch, terminate, and inspect applications
- **UI automation** — semantic element interaction via accessibility tree, coordinate fallback
- **Maestro E2E tests** — deterministic YAML-based test flows with structured reports
- **Observability** — screenshots, logcat, screen recording (scrcpy), crash diagnostics
- **MCP server** — structured tool interface for AI agents (Hermes, Claude, Cursor, etc.)
- **Safety engine** — fail-closed operation classification; destructive ops require explicit approval
- **Tauri desktop app** — dashboard, device manager, job center, and settings

## Architecture

```
                    AI AGENTS (MCP clients)
                              │
                    MCP SERVER (TypeScript/Node)
                              │
                    VERSIONED CORE API (JSON-line IPC)
                              │
                         RUST CORE
                              │
           +------------------+------------------+
           |                  |                  |
     Device Manager     Job Scheduler      Safety Engine
           |                  |                  |
           +------------------+------------------+
                              │
                    PLATFORM ADAPTERS
                              │
              +--------------+--------------+
              |              |              |
             ADB           Maestro         scrcpy
              |              |              |
              +--------------+--------------+
                              │
                  ANDROID EMULATORS

          TAURI DESKTOP APP (React/TypeScript)
```

See [`docs/architecture/SYSTEM_OVERVIEW.md`](docs/architecture/SYSTEM_OVERVIEW.md) for the full system design.

## Prerequisites (Windows)

| Requirement | Notes |
|---|---|
| Windows 10/11 x64 | Primary target |
| Android SDK | With platform-tools and emulator |
| Java 17+ | For Maestro |
| Node.js LTS | For MCP server |
| Rust (stable) | For building the core |
| WebView2 | Present by default on Windows 11 |

See [`docs/development/SETUP.md`](docs/development/SETUP.md) for full setup instructions.

## Repository Layout

```
DroidFoundry/
├── apps/
│   ├── desktop/          # Tauri desktop application (React + TS)
│   └── mcp-server/       # MCP server (TypeScript/Node)
├── crates/               # Rust workspace (12 crates)
├── integrations/         # External tool adapters
├── protocols/            # Shared JSON schemas and IPC contracts
├── tests/                # Integration, E2E, and security tests
├── examples/             # Example flows, MCP client configs
├── scripts/              # Development and release scripts
├── docs/                 # All documentation
├── Cargo.toml            # Rust workspace root
├── pnpm-workspace.yaml   # pnpm workspace root
├── rust-toolchain.toml   # Pinned Rust toolchain
├── PLAN.md               # Project plan
├── TASKS.md              # Task register
├── MILESTONES.md         # Quality gates
├── DECISIONS.md          # ADRs
├── ROADMAP.md            # Release roadmap
└── LICENSE               # Apache-2.0
```

## Quick Start (Developer)

```bash
# 1. Clone
git clone https://github.com/SkyDencer/DroidFoundry.git
cd DroidFoundry

# 2. Install pnpm dependencies
pnpm install

# 3. Build Rust workspace
cargo build

# 4. Run tests
cargo test

# 5. Start MCP server (after core is running)
pnpm --filter mcp-server start
```

## Documentation

| Document | Path |
|---|---|
| System Overview | `docs/architecture/SYSTEM_OVERVIEW.md` |
| Component Boundaries | `docs/architecture/COMPONENT_BOUNDARIES.md` |
| Core API Spec | `docs/architecture/CORE_API.md` |
| Event Model | `docs/architecture/EVENT_MODEL.md` |
| IPC Protocol | `docs/architecture/IPC_PROTOCOL.md` |
| Technology Decisions | `docs/architecture/TECHNOLOGY_DECISIONS.md` |
| Upstream Audit | `docs/architecture/UPSTREAM_AUDIT.md` |
| Threat Model | `docs/security/THREAT_MODEL.md` |
| Permission Model | `docs/security/PERMISSION_MODEL.md` |
| Setup Guide | `docs/development/SETUP.md` |
| Building Guide | `docs/development/BUILDING.md` |

## Security

DroidFoundry follows a **fail-closed** safety model by default:

- Emulator-only (physical devices are disabled unless explicitly opted in)
- No unrestricted shell execution
- Destructive operations require explicit approval tokens
- No telemetry
- Local IPC only (no network exposure)

See [`docs/security/THREAT_MODEL.md`](docs/security/THREAT_MODEL.md) and [`SECURITY.md`](SECURITY.md).

## License

[Apache-2.0](LICENSE)

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`ROADMAP.md`](ROADMAP.md).
