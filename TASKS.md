# DroidFoundry — Task Register

**Last updated:** 2026-12-24 (night closeout)

Status: ✅ Done · 🔄 In Progress · ⏳ Not Started · 🚫 Blocked · ⏸️ DEFERRED-BY-USER

---

## Deferred-by-User Register (resume points)

| ID | Task | Status | Why | Resume Point |
|---|---|---|---|---|
| D-1 | Live E2E: system image → AVD → emulator → Maestro flow | ⏸️ DEFERRED-BY-USER | dl.google.com `sys-img/*` 404 (direct + proxy 10808); new sdkmanager needs `android-cli.exe` (404) and won't run offline | When dl.google.com reachable: `sdkmanager --install "system-images;android-35;google_apis;x86_64"` → `avdmanager create avd -n test_avd -k "system-images;android-35;google_apis;x86_64"` → start → `droidfoundry emulators wait` → `maestro test examples/maestro-flows/login-test.yaml --device <serial>` |
| D-2 | Tauri MSI build (Gate G) | ⏸️ DEFERRED-BY-USER | `@tauri-apps/cli` npm install not run (registry TLS flake); clean-install test needs second machine | `npm i` in `apps/desktop` → `pnpm --filter desktop tauri build -- --bundle msi` → test install on clean Win11 |
| D-3 | git push to origin | ⏸️ DEFERRED-BY-USER | PAT lacks `workflow` scope; remote hard-refuses pushes touching `.github/workflows/ci.yml` | Grant `workflow` scope to PAT, or push payload without the CI file; 13 commits ready on `main` (tip `a6cf0a5`+) |

> These rows are the resume contract: a later «بریم سمش» reopens from THIS register, not from memory.

---

## Phase 0 — Workspace & Environment Audit

| ID | Task | Status |
|---|---|---|
| T-0.1 | Initialize git repo + remote | ✅ |
| T-0.2 | Audit Windows environment | ✅ |
| T-0.3 | Discover Android SDK + ADB | ✅ |
| T-0.4 | Check toolchain (Node, Java, Rust) | ✅ |
| T-0.5 | Install Rust (was missing) | ✅ |
| T-0.6 | Write INITIAL_AUDIT.md | ✅ |
| T-0.7 | Write ENVIRONMENT_REPORT.md | ✅ |
| T-0.8 | Write INITIAL_RISK_REGISTER.md | ✅ |
| T-0.9 | Git commit Phase 0 | ✅ |

---

## Phase 1 — Architecture & Research

| ID | Task | Status |
|---|---|---|
| T-1.1 | Write SYSTEM_OVERVIEW.md | ✅ |
| T-1.2 | Write COMPONENT_BOUNDARIES.md | ✅ |
| T-1.3 | Write CORE_API.md | ✅ |
| T-1.4 | Write EVENT_MODEL.md | ✅ |
| T-1.5 | Write TECHNOLOGY_DECISIONS.md | ✅ |
| T-1.6 | Write UPSTREAM_AUDIT.md | ✅ |
| T-1.7 | Write IPC_PROTOCOL.md | 🔄 (subagent) |
| T-1.8 | Write THREAT_MODEL.md | 🔄 (subagent) |
| T-1.9 | Write PERMISSION_MODEL.md | 🔄 (subagent) |
| T-1.10 | Write PLAN.md | ✅ |
| T-1.11 | Write TASKS.md | ✅ (this file) |
| T-1.12 | Write MILESTONES.md | ⏳ |
| T-1.13 | Write DECISIONS.md | ⏳ |
| T-1.14 | Write README.md | ⏳ |
| T-1.15 | Write ROADMAP.md | ⏳ |
| T-1.16 | Write CONTRIBUTING.md | ⏳ |
| T-1.17 | Write SECURITY.md | ⏳ |
| T-1.18 | Write LICENSE (Apache-2.0) | ⏳ |
| T-1.19 | Write docs/development/SETUP.md | ⏳ |
| T-1.20 | Write docs/development/BUILDING.md | ⏳ |
| T-1.21 | Write docs/project/STATUS.md | ⏳ |
| T-1.22 | Git commit Phase 1 | ⏳ |

---

## Phase 3 — Repository Foundation

| ID | Task | Status |
|---|---|---|
| T-3.1 | Create Rust workspace (`Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`) | ⏳ |
| T-3.2 | Create `droidfoundry-domain` crate (domain models) | ⏳ |
| T-3.3 | Create `droidfoundry-core` crate (orchestrator) | ⏳ |
| T-3.4 | Create `droidfoundry-process` crate (process supervisor) | ⏳ |
| T-3.5 | Create `droidfoundry-safety` crate (safety engine) | ⏳ |
| T-3.6 | Create `droidfoundry-config` crate | ⏳ |
| T-3.7 | Create `droidfoundry-events` crate | ⏳ |
| T-3.8 | Create `droidfoundry-adb` crate | ⏳ |
| T-3.9 | Create `droidfoundry-device` crate | ⏳ |
| T-3.10 | Create `droidfoundry-emulator` crate | ⏳ |
| T-3.11 | Create `droidfoundry-jobs` crate | ⏳ |
| T-3.12 | Create `droidfoundry-artifacts` crate | ⏳ |
| T-3.13 | Create `droidfoundry-diagnostics` crate | ⏳ |
| T-3.14 | Create `droidfoundry-platform-windows` crate | ⏳ |
| T-3.15 | Verify `cargo build` + `cargo test` (empty crates) | ⏳ |
| T-3.16 | Create pnpm workspace + `apps/mcp-server` scaffold | ⏳ |
| T-3.17 | Create `apps/desktop` Tauri scaffold | ⏳ |
| T-3.18 | Create `protocols/` shared JSON schemas | ⏳ |
| T-3.19 | Create `.github/workflows/ci.yml` | ⏳ |
| T-3.20 | Create `tests/` directory structure | ⏳ |
| T-3.21 | Git commit Phase 3 | ⏳ |

---

## Phase 4 — Rust Core & Domain

| ID | Task | Status |
|---|---|---|
| T-4.1 | Domain models: Device, Emulator, Job, Artifact, Session | ⏳ |
| T-4.2 | Job state machine (with transition validation) | ⏳ |
| T-4.3 | Error model (thiserror + domain error enum) | ⏳ |
| T-4.4 | Event type definitions | ⏳ |
| T-4.5 | Unit tests for domain models | ⏳ |
| T-4.6 | Unit tests for job state machine | ⏳ |

---

## Phase 5 — Windows Platform & ADB

| ID | Task | Status |
|---|---|---|
| T-5.1 | SDK environment discovery (paths, versions) | ⏳ |
| T-5.2 | ADB process management (structured args, timeouts) | ⏳ |
| T-5.3 | Device discovery via `adb devices` | ⏳ |
| T-5.4 | Device inspection (serial, state, capabilities) | ⏳ |
| T-5.5 | Integration tests with real ADB on host | ⏳ |

---

## Phase 6 — Emulator Management

| ID | Task | Status |
|---|---|---|
| T-6.1 | AVD discovery (`avdmanager list`) | ⏳ |
| T-6.2 | Emulator start + boot readiness detection | ⏳ |
| T-6.3 | Emulator stop / restart | ⏳ |
| T-6.4 | AVD creation workflow | ⏳ |
| T-6.5 | Destructive op approval (wipe, delete) | ⏳ |
| T-6.6 | Integration tests with real emulator on host | ⏳ |

---

## Phase 11 — MCP Server

| ID | Task | Status |
|---|---|---|
| T-11.1 | MCP server scaffold (TypeScript, Zod) | ⏳ |
| T-11.2 | Rust Core IPC client (JSON-line over pipe/UDS) | ⏳ |
| T-11.3 | Tool registration + Zod input validation | ⏳ |
| T-11.4 | Structured error mapping | ⏳ |
| T-11.5 | Integration test with real MCP client | ⏳ |

---

## Phase 12 — Tauri Desktop

| ID | Task | Status |
|---|---|---|
| T-12.1 | Tauri app scaffold (React + TS) | ⏳ |
| T-12.2 | Dashboard (real backend data) | ⏳ |
| T-12.3 | Device manager UI | ⏳ |
| T-12.4 | Emulator manager UI | ⏳ |
| T-12.5 | Job center UI | ⏳ |
| T-12.6 | Settings + MCP status UI | ⏳ |
