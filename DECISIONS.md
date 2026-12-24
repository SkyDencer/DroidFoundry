# DroidFoundry — Architectural Decision Records

**Last updated:** 2026-12-24

---

## D-01: Rust Toolchain
- **Status:** Accepted
- **Decision:** Stable Rust (1.100.1), edition 2021
- **Rationale:** Spec requires stable; MSVC toolchain verified on host
- **Consequences:** `rust-toolchain.toml` pins version; CI uses same version

## D-02: Async Runtime
- **Status:** Accepted
- **Decision:** tokio multi-thread
- **Rationale:** Standard; concurrent device ops and process supervision
- **Consequences:** All async subsystems use tokio; no blocking calls in async context

## D-03: Error Model
- **Status:** Accepted
- **Decision:** `thiserror` at crate boundaries; `anyhow` internally
- **Rationale:** Typed public API; ergonomic internal handling
- **Consequences:** `droidfoundry-domain` defines the public error enum; no internal errors leak

## D-04: IPC Protocol
- **Status:** Accepted
- **Decision:** JSON-line over named pipe (Windows) / UDS (Unix)
- **Rationale:** Local-only, no network exposure, no auth required
- **Consequences:** No HTTP service for core; Tauri links to core directly; MCP server uses IPC client
- **Pipe name:** `\\.\pipe\droidfoundry-core-{pid}` (Windows)
- **UDS path:** `/tmp/droidfoundry-core-{uid}.sock` (Unix)

## D-05: MCP Transport
- **Status:** Accepted
- **Decision:** stdio primary; optional Streamable HTTP (loopback only)
- **Rationale:** stdio is standard for CLI agent clients; HTTP for persistent local integrations
- **Security:** HTTP bound to 127.0.0.1; no public endpoint
- **Consequences:** No unauthenticated network endpoint

## D-06: Desktop Framework
- **Status:** Accepted
- **Decision:** Tauri 2.x + React 18 + TypeScript
- **Rationale:** Lightweight; typed Rust commands; WebView2 on Windows
- **Consequences:** No Electron; UI state via Zustand

## D-07: UI State Management
- **Status:** Accepted
- **Decision:** Zustand + React Context
- **Rationale:** Lightweight; no heavy component library needed for developer tool
- **Consequences:** No Redux; minimal bundle size

## D-08: Local Database
- **Status:** Accepted
- **Decision:** SQLite via `rusqlite` (bundled)
- **Rationale:** Job/test history persists across restarts; binary artifacts on filesystem
- **Consequences:** `droidfoundry-config` owns DB path; migration versioning required

## D-09: E2E Test Engine
- **Status:** Accepted
- **Decision:** Maestro (external CLI, Apache-2.0)
- **Rationale:** Mature, deterministic, YAML-based; do not reimplement
- **Consequences:** `droidfoundry-jobs` includes Maestro adapter; Java 17 required on host

## D-10: UI Hierarchy Provider
- **Status:** Accepted
- **Decision:** ADB `uiautomator dump` primary; Android Agent MCP optional
- **Rationale:** No APK install required; works on all emulators
- **Consequences:** ADB-based fallback always available; semantic provider is an extension

## D-11: Live Screen Viewer
- **Status:** Accepted
- **Decision:** scrcpy (external binary)
- **Rationale:** Mature, low-latency; do not reinvent
- **Consequences:** Feature-gated if scrcpy not installed; loopback-only port binding

## D-12: Process Management
- **Status:** Accepted
- **Decision:** Custom Rust process supervisor in `droidfoundry-process`
- **Rationale:** Windows process trees differ from Unix; must handle structured args, timeouts, cancellation
- **Consequences:** No shell interpolation; all args passed as `Vec<String>`

## D-13: Cargo Target Directory
- **Status:** Accepted
- **Decision:** Override to `G:\.cargo-target` via `.cargo/config.toml`
- **Rationale:** C: has only ~26 GB free; build artifacts are large
- **Consequences:** CI may use default; local dev uses G:

## D-14: Package Manager
- **Status:** Accepted
- **Decision:** pnpm (workspace mode)
- **Rationale:** Already installed; disk-efficient for monorepo
- **Consequences:** `pnpm-workspace.yaml` at repo root; no npm/yarn

## D-15: License
- **Status:** Accepted
- **Decision:** Apache-2.0
- **Rationale:** Permissive; compatible with all dependency licenses (MIT, Apache-2.0)
- **Consequences:** No GPL dependencies allowed; audit in Phase 15

## D-16: CI Provider
- **Status:** Accepted
- **Decision:** GitHub Actions
- **Rationale:** Free for public repos; no private runner dependency
- **Consequences:** `.github/workflows/ci.yml` with Rust + Node + Tauri matrix

## D-17: Default Safety Policy
- **Status:** Accepted
- **Decision:** Emulator-only; no physical devices; no unrestricted shell; destructive ops require approval
- **Rationale:** Fail-closed; physical device opt-in is explicit user action
- **Consequences:** `droidfoundry-safety` enforces; physical device access requires config change

## D-18: Artifact Storage
- **Status:** Accepted
- **Decision:** Filesystem under user-configurable base path; SQLite for metadata only
- **Rationale:** Large binaries (screenshots, videos) do not belong in DB
- **Consequences:** Default path: `%LOCALAPPDATA%\DroidFoundry\artifacts`

## D-19: Configuration Location
- **Status:** Accepted
- **Decision:** `%APPDATA%\DroidFoundry\config.toml` (Windows); `~/.config/droidfoundry/config.toml` (Unix)
- **Rationale:** Standard Windows/Unix config locations
- **Consequences:** Schema versioning; migration on load

## D-20: Telemetry
- **Status:** Accepted
- **Decision:** No telemetry by default; opt-in only; clearly documented
- **Rationale:** Spec requires local-first, no mandatory SaaS
- **Consequences:** All external tools configured to disable telemetry (Maestro, mobile-mcp)
