# DroidFoundry — Component Boundaries

**Status:** Phase 1  
**Date:** 2026-12-24

---

## Boundary 1: Rust Core ↔ MCP Server

**Contract:** JSON-line IPC over named pipe (Windows) / UDS (Unix)

| Direction | Data |
|---|---|
| MCP → Core | `device.*`, `emulator.*`, `app.*`, `ui.*`, `automation.*`, `maestro.*`, `logcat.*`, `job.*`, `approval.*` methods |
| Core → MCP | Results, errors, events (pushed as async messages) |

**Rules:**
- MCP server must NOT hold device state; it queries the Core
- All tool responses are bounded (screenshots → artifact reference, not base64)
- Tool inputs validated with Zod before sending to Core
- Tool outputs normalized from Core's structured responses

---

## Boundary 2: Rust Core ↔ Tauri Desktop

**Contract:** Tauri commands (synchronous, typed Rust functions) + Tauri events (async pushes)

| Direction | Data |
|---|---|
| UI → Rust | Tauri `@invoke` commands: `device_list`, `emulator_start`, `job_get`, etc. |
| Rust → UI | Tauri events: `device-connected`, `job-progress`, `emulator-ready`, `approval-required` |

**Rules:**
- Commands are thin wrappers around Core API; no domain logic in Tauri layer
- Events use versioned event types from `droidfoundry-events`
- UI must not construct ADB commands; all device operations go through Core
- No arbitrary shell execution exposed to frontend

---

## Boundary 3: Rust Core ↔ External Tools

**Contract:** Structured process invocation (no shell interpolation)

| Tool | Invocation Method |
|---|---|
| ADB | `adb` binary from SDK; args passed as `Vec<String>`; no shell |
| Emulator | `emulator` binary; args from AVD config; boot readiness via `adb wait-for-device` |
| Maestro | `maestro` CLI; args as structured array; output parsed as JSON |
| scrcpy | `scrcpy` binary; args for recording; process tree tracking |

**Rules:**
- All external processes tracked by `droidfoundry-process`
- Timeouts enforced via process handle (not just `select`)
- Cancellation kills the process tree, not just the root process
- Output buffers bounded (default 1 MB) to prevent OOM
- Process exit code ≠ operation success; structured result required

---

## Boundary 4: Safety Engine (within Rust Core)

**Position:** Between API layer and execution layer

```
Request → Safety.check(op, device, approval)
         ├── read-only: pass through
         ├── non-destructive: pass through
         └── destructive: requires valid approval token
               ├── approval.pending → 403 ApprovalRequired
               ├── approval.approved (correct device+op) → pass
               └── approval.rejected/expired/wrong-device → 403
```

**Rules:**
- Safety checks are fail-closed: unknown serial → reject
- Approval tokens are operation-scoped and device-scoped
- No cross-device approval propagation
- Approval expiry: configurable, default 300 seconds

---

## Crate Dependency Graph

```
droidfoundry-domain          (no deps)
        │
droidfoundry-config          (domain)
        │
droidfoundry-events          (domain, config)
        │
droidfoundry-safety          (domain, config, events)
        │
droidfoundry-process         (domain, events)
        │
droidfoundry-adb             (domain, process, config)
        │
droidfoundry-device          (domain, adb, events)
        │
droidfoundry-emulator        (domain, device, process, config)
        │
droidfoundry-jobs            (domain, events, safety, artifacts)
        │
droidfoundry-artifacts       (domain, config)
        │
droidfoundry-diagnostics    (domain, events, artifacts)
        │
droidfoundry-platform-windows(process, device)
        │
droidfoundry-core            (all of the above — orchestrator)
```

**Tauri desktop binary** links `droidfoundry-core` directly.  
**MCP server** communicates with a running Core instance via IPC pipe.

---

## File Ownership Map

| Path | Primary Owner |
|---|---|
| `crates/droidfoundry-domain` | Core team (Rust) |
| `crates/droidfoundry-core` | Core team (Rust) |
| `crates/droidfoundry-process` | Core team (Rust) |
| `crates/droidfoundry-adb` | Core team (Rust) |
| `crates/droidfoundry-device` | Core team (Rust) |
| `crates/droidfoundry-emulator` | Core team (Rust) |
| `crates/droidfoundry-jobs` | Core team (Rust) |
| `crates/droidfoundry-safety` | Core team (Rust) |
| `crates/droidfoundry-config` | Core team (Rust) |
| `crates/droidfoundry-events` | Core team (Rust) |
| `crates/droidfoundry-artifacts` | Core team (Rust) |
| `crates/droidfoundry-diagnostics` | Core team (Rust) |
| `crates/droidfoundry-platform-windows` | Core team (Rust) |
| `apps/mcp-server/src/*` | TS/MCP team |
| `apps/desktop/src/*` | UI team |
| `apps/desktop/src-tauri/*` | UI team (Rust side) |
| `protocols/*` | Architecture (shared) |
| `tests/*` | QA (all teams) |
| `docs/*` | All teams (as applicable) |
