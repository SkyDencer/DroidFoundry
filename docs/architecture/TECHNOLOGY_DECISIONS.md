# DroidFoundry — Technology Decisions

**Date:** 2026-12-24  
**Status:** Baseline decisions; updated as Phase 1 progresses

---

## D-01: Rust version
- **Decision:** stable (1.100.1 installed on host)
- **Rationale:** Spec requires stable Rust; pinned via `rust-toolchain.toml`
- **Affects:** All `crates/`

## D-02: Async runtime
- **Decision:** tokio (multi-thread)
- **Rationale:** Standard, widely maintained; required for concurrent device operations and process supervision
- **Affects:** `droidfoundry-core`, `droidfoundry-process`

## D-03: Error model
- **Decision:** `thiserror` for public crate boundaries; `anyhow` for internal application code
- **Rationale:** Typed errors at API boundaries; ergonomic internal handling
- **Affects:** All crates; `droidfoundry-domain` defines the public error enum

## D-04: Serialization
- **Decision:** serde + serde_json
- **Rationale:** Standard; used for config, IPC payloads, artifact metadata
- **Affects:** All crates

## D-05: Logging
- **Decision:** tracing + tracing-subscriber
- **Rationale:** Structured, filterable, zero-cost when disabled
- **Affects:** All crates; UI displays filtered events

## D-06: MCP SDK
- **Decision:** `@modelcontextprotocol/sdk` (official TypeScript SDK)
- **Rationale:** Spec-compliant; maintained by the MCP specification maintainers
- **Affects:** `apps/mcp-server`

## D-07: MCP transport
- **Decision:** stdio (primary) + optional Streamable HTTP
- **Rationale:** stdio is the standard for local CLI agent clients; HTTP for local integrations requiring persistent connection
- **Security:** HTTP bound to loopback only; no public endpoint
- **Affects:** `apps/mcp-server`

## D-08: Desktop framework
- **Decision:** Tauri 2.x + React 18 + TypeScript
- **Rationale:** Lightweight (no Electron), typed Rust commands, WebView2 on Windows
- **Affects:** `apps/desktop`

## D-09: UI state management
- **Decision:** Zustand (lightweight) + React Context for app-wide state
- **Rationale:** Avoids heavy component libraries; developer tool use case
- **Affects:** `apps/desktop`

## D-10: Local storage
- **Decision:** SQLite via `rusqlite` (bundled) for job history, test history, and metadata
- **Rationale:** Spec permits; avoids in-memory-only state loss; binary artifacts stored on filesystem
- **Affects:** `droidfoundry-config`, `droidfoundry-artifacts`

## D-11: E2E test engine
- **Decision:** Maestro (external CLI, Apache-2.0)
- **Rationale:** Mature, deterministic, YAML-based; do not reimplement
- **Affects:** `droidfoundry-jobs` (Maestro adapter)

## D-12: UI hierarchy provider
- **Decision:** ADB `uiautomator dump` as primary; Android Agent MCP as optional semantic provider
- **Rationale:** No APK install required; works on all emulators; accessibility-based provider is an extension
- **Affects:** `droidfoundry-device`

## D-13: Live screen viewer
- **Decision:** scrcpy (external binary)
- **Rationale:** Mature, low-latency; do not reinvent video transport
- **Affects:** `apps/desktop` Live Viewer; `droidfoundry-process`

## D-14: Process management
- **Decision:** Custom Rust process supervisor in `droidfoundry-process`
- **Rationale:** Windows process trees differ from Unix; must handle structured args (no shell interpolation), timeouts, cancellation
- **Affects:** All external tool invocations

## D-15: IPC between TS and Rust
- **Decision:** Unix domain socket (Linux/macOS) / Named pipe (Windows) with JSON-line protocol
- **Rationale:** Local-only, no network exposure; versioned JSON protocol; Tauri commands go directly to Rust
- **Affects:** `droidfoundry-core` API, `apps/mcp-server`

## D-16: Cargo target directory
- **Decision:** Override to `G:\.cargo-target` via `.cargo/config.toml`
- **Rationale:** C: has only ~26 GB free; build artifacts are large
- **Affects:** Build system, CI

## D-17: pnpm vs npm
- **Decision:** pnpm (workspace)
- **Rationale:** Already installed; faster, disk-efficient for monorepo
- **Affects:** `apps/desktop`, `apps/mcp-server`

## D-18: GitHub CI
- **Decision:** GitHub Actions (Rust + Node + Tauri matrix)
- **Rationale:** Free for public repos; no private runner dependency
- **Affects:** `.github/workflows/`

## D-19: Rust edition
- **Decision:** 2021 (stable, no breaking changes from 2018)
- **Rationale:** Broadest crate compatibility
- **Affects:** All crates

## D-20: Rust license check
- **Decision:** All dependencies must be MIT or Apache-2.0
- **Rationale:** Clean licensing for open-source release
- **Affects:** All crates; audit in Phase 15
