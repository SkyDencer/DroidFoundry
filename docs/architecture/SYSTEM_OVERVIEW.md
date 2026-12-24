# DroidFoundry — System Architecture Overview

**Status:** Phase 1  
**Date:** 2026-12-24

---

## High-Level Architecture

```
                        ┌─────────────────────┐
                        │    AI AGENTS / MCP  │
                        │   CLIENTS (Hermes,  │
                        │   Claude, Cursor)   │
                        └──────────┬───────────┘
                                   │ stdio / HTTP loopback
                        ┌──────────▼───────────┐
                        │   MCP SERVER         │
                        │   (TypeScript/Node)  │
                        │   apps/mcp-server    │
                        └──────────┬───────────┘
                                   │ JSON-line IPC (named pipe / UDS)
                        ┌──────────▼───────────┐
                        │   RUST CORE          │
                        │   crates/*           │
                        │                     │
                        │  ┌─────────────────┐ │
                        │  │ droidfoundry-   │ │
                        │  │ core            │ │
                        │  │ (orchestrator)  │ │
                        │  └────────┬────────┘ │
                        │   ┌────────┴────────┐│
                        │   ▼        ▼        ▼│
                        │  device  jobs   safety│
                        │  emulator adb      │
                        └──────────┬───────────┘
                                   │
              ┌────────────────────┼────────────────────┐
              │                    │                    │
     ┌────────▼────────┐  ┌────────▼────────┐  ┌────────▼────────┐
     │  ADB            │  │  Maestro CLI    │  │  scrcpy         │
     │  (platform-tools│  │  (external)     │  │  (external)     │
     │  in SDK)        │  │                │  │                 │
     └────────┬────────┘  └────────┬────────┘  └────────┬────────┘
              │                    │                    │
              └────────────────────┼────────────────────┘
                                   │
                        ┌──────────▼───────────┐
                        │  ANDROID EMULATORS   │
                        │  (Android SDK)        │
                        └──────────────────────┘

     ┌──────────────────────────────────────────────────────────┐
     │  TAURI DESKTOP APPLICATION                               │
     │  apps/desktop (React + TypeScript)                       │
     │                                                          │
     │  Dashboard │ Devices │ Emulators │ Jobs │ Automation │ MCP │
     │  Logs │ Artifacts │ Settings                                        │
     │                                                          │
     │  Rust Commands (typed, no shell)                          │
     │  Tauri Events (async updates from core)                   │
     └──────────────────────────────────────────────────────────┘
```

---

## Component Responsibilities

### Rust Core (`crates/`)

| Crate | Responsibility |
|---|---|
| `droidfoundry-domain` | Core domain models: Device, Emulator, Job, Artifact, Session |
| `droidfoundry-core` | Application orchestrator; wires subsystems; owns global state |
| `droidfoundry-device` | Device registry; ADB discovery; device identity; capability detection |
| `droidfoundry-adb` | Typed ADB operations (no raw shell); process management |
| `droidfoundry-emulator` | AVD discovery; emulator lifecycle; boot readiness detection |
| `droidfoundry-process` | Process supervisor; Windows process trees; timeouts; cancellation |
| `droidfoundry-jobs` | Job scheduler; state machine; execution tracking |
| `droidfoundry-safety` | Operation classification; device policy; approval engine |
| `droidfoundry-config` | Versioned configuration; schema migration; safe defaults |
| `droidfoundry-events` | Event bus; versioned event types; subscription management |
| `droidfoundry-artifacts` | Artifact storage; metadata; retention policy |
| `droidfoundry-diagnostics` | Diagnostic bundles; crash collection; log aggregation |
| `droidfoundry-platform-windows` | Windows-specific process, pipe, and filesystem operations |

### TypeScript Layer (`apps/`)

| App | Responsibility |
|---|---|
| `apps/mcp-server` | MCP protocol server; tool registration; Rust Core IPC client; Zod validation |
| `apps/desktop` | Tauri desktop application; React UI; typed Rust commands |

### Shared Protocols (`protocols/`)

| File | Purpose |
|---|---|
| `core-api` | Core API specification (JSON-line IPC contract) |
| `events` | Event schema (versioned) |
| `schemas` | Error schema, approval schema, tool input/output schemas |
| `versioning` | API version compatibility policy |

---

## IPC Design

**Protocol:** JSON-line over named pipe (Windows) / Unix domain socket (Linux/macOS)

**Pipe name:** `\\.\pipe\droidfoundry-core-{pid}` (Windows)  
**UDS path:** `/tmp/droidfoundry-core-{uid}.sock` (Unix)

**Message format:**
```json
{"id":"req-001","method":"device.list","params":{}}
{"id":"req-001","result":{"devices":[...]}}
{"id":"req-001","error":{"code":"device_not_found","message":"..."}}
```

**Security:**
- Pipe/UDS is not network-accessible
- No authentication required (local-only, single-user)
- Destructive operations require explicit approval token
- All responses are size-bounded (artifacts returned as references, not inline)

---

## Safety Model

**Default policy (fail-closed):**
- Emulator-only (physical devices disabled)
- No unrestricted shell
- Destructive operations require explicit approval
- Unknown serials are rejected

**Operation classes:**
1. **Read-only** — no approval needed
2. **Non-destructive write** — no approval needed
3. **Destructive** — requires approval token

See `docs/security/THREAT_MODEL.md` for full threat model.
