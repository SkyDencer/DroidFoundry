# DroidFoundry — Permission and Approval Model

**Status:** Phase 1 — Baseline
**Version:** permission-model/v1
**Safety Engine:** `droidfoundry-safety` crate

---

## 1. Scope

This document defines:

1. The **operation classification** table (read-only / non-destructive write / destructive) for every Core API method.
2. The **approval token** design: scope, expiry, revocation, and validation rules.
3. **Fail-closed** behavior rules for the safety engine.
4. The **default policy** (emulator-only) and the **physical device opt-in** process.
5. The **approval state machine** and its transitions.

All enforcement happens in the `droidfoundry-safety` crate, positioned between
the Core API layer and the execution layer (see `COMPONENT_BOUNDARIES.md`
Boundary 4). No request reaches ADB or an external tool without passing
through the safety engine.

---

## 2. Operation Classification

Every Core API method is assigned to exactly one of three classes:

| Class | Definition | Approval Required |
|---|---|---|
| **Read-only** (`RO`) | Observes state; does not modify the device, the host filesystem, or process state. | No |
| **Non-destructive write** (`NDW`) | Creates or updates resources in a reversible or additive way; failure to undo is acceptable (e.g. re-launching a running app). | No |
| **Destructive** (`D`) | Irreversibly removes, resets, or overwrites state; or performs an action that cannot be undone without a fresh user intent. | **Yes** — valid, unexpired, matching approval token required |

### 2.1 Classification Table

| Method | Class | Notes |
|---|---|---|
| `environment.get_status` | RO | |
| `environment.check_dependencies` | RO | |
| `environment.get_sdk_info` | RO | |
| `device.list` | RO | |
| `device.get_info` | RO | |
| `device.select` | RO | Changes local selection state only |
| `device.get_state` | RO | |
| `emulator.list` | RO | |
| `emulator.get_info` | RO | |
| `emulator.start` | NDW | Launching a process; reversible via `emulator.stop` |
| `emulator.restart` | NDW | Reversible; same as stop + start |
| `emulator.wait_until_ready` | RO | Polls boot state |
| `emulator.create` | NDW | Creates a new AVD; deletable |
| `emulator.delete` | **D** | Removes AVD config + data partition |
| `emulator.stop` | NDW | Stops a process; reversible via `emulator.start` |
| `emulator.wipe_data` | **D** | Irreversible data partition reset |
| `app.list` | RO | |
| `app.install` | **D** | Installs arbitrary code on the device |
| `app.uninstall` | **D** | Removes app + its data |
| `app.launch` | NDW | Idempotent; already-running app is just focused |
| `app.terminate` | NDW | App can be relaunched; no data loss |
| `app.get_info` | RO | |
| `app.clear_data` | **D** | Irreversible app data wipe |
| `ui.get_hierarchy` | RO | |
| `ui.find_elements` | RO | |
| `ui.tap` | NDW | UI interaction; no state removal |
| `ui.long_press` | NDW | |
| `ui.swipe` | NDW | |
| `ui.scroll` | NDW | |
| `ui.input_text` | NDW | |
| `ui.press_key` | NDW | |
| `ui.take_screenshot` | RO | Read from framebuffer |
| `automation.get_providers` | RO | |
| `automation.get_capabilities` | RO | |
| `automation.start_session` | NDW | Creates a session object; no device write |
| `automation.observe` | RO | |
| `automation.execute_action` | NDW | Bounded UI actions only; no destructive ops dispatched |
| `automation.end_session` | NDW | |
| `maestro.list_flows` | RO | |
| `maestro.validate_flow` | RO | |
| `maestro.run_flow` | **D** | Flow may contain `shell` steps or install steps; treated as destructive by default |
| `maestro.get_run_status` | RO | |
| `maestro.get_report` | RO | |
| `logcat.read` | RO | |
| `logcat.search` | RO | |
| `diagnostics.collect` | RO | Writes local artifacts only; no device modification |
| `diagnostics.get_report` | RO | |
| `artifact.list` | RO | |
| `artifact.get_metadata` | RO | |
| `artifact.export` | NDW | Writes to host filesystem within boundary; no device modification |
| `job.get` | RO | |
| `job.list` | RO | |
| `job.cancel` | NDW | Stops a job; artifacts already written are not deleted |
| `job.get_progress` | RO | |
| `approval.list_pending` | RO | |
| `approval.get` | RO | |
| `approval.respond` | **D** | Grants or denies a destructive operation; itself an authorization event |

### 2.2 Classification Rules

- **Default is destructive.** A new method that is not explicitly classified
  RO or NDW in this table is treated as **D** by the safety engine
  (fail-closed). This prevents a new method from silently bypassing approval
  gating.
- `automation.execute_action` is NDW because the action enum is bounded to
  UI primitives (tap, scroll, type, key). Any future action type that
  performs a destructive side effect **must** be classified D in this table
  and in the safety engine's catalog before it is shipped.
- `maestro.run_flow` is D regardless of the flow content. The safety engine
  does **not** parse flow files to determine per-step classification; the
  entire flow execution is approval-gated. This is a conservative choice
  documented in `THREAT_MODEL.md` T-12.

---

## 3. Approval Token Design

### 3.1 Token Fields

| Field | Type | Description |
|---|---|---|
| `approvalId` | string (UUID v4) | Unique identifier for the approval record |
| `operation` | string | Exact method name the token authorizes, e.g. `"emulator.wipe_data"` |
| `targetSerial` | string | Exact device serial the token authorizes, e.g. `"emulator-5554"` |
| `issuedAt` | ISO-8601 UTC | Timestamp of issuance |
| `expiresAt` | ISO-8601 UTC | Timestamp after which the token is invalid |
| `issuedBy` | string | `"tauri-ui"` (only the Tauri desktop app may mint tokens) |
| `state` | enum | `pending`, `approved`, `rejected`, `expired`, `consumed`, `revoked` |
| `secret` | 256-bit hex string | Cryptographically random nonce; embedded in the token string |

The **token string** transmitted to the client (if exposed) is:
```
approvalId + ":" + secret
```
The client (Tauri app) presents it in the `approval.respond` call. The safety
engine validates all fields on every use.

### 3.2 Scope Rules

- **Operation-scoped:** A token for `emulator.wipe_data` is valid only for
  `emulator.wipe_data`. It cannot be used for `emulator.delete` or
  `app.uninstall`.
- **Device-scoped:** A token for `emulator-5554` is invalid for
  `emulator-5556`. Serial matching is exact-string; no wildcard or prefix
  matching.
- **No cross-device propagation:** An approval for one device does not
  imply approval for any other device.
- **Single-use:** A token in `approved` state is transitioned to `consumed`
  on first successful application. A `consumed` token is rejected on any
  subsequent use with `approval_expired` (the error code `approval_expired`
  covers both time-expiry and post-consumption reuse to avoid leaking
  internal state).

### 3.3 Expiry

- **Default expiry:** 300 seconds (5 minutes) from `issuedAt`.
- **Configurable:** The expiry duration is read from `droidfoundry-config`
  (`approval.expiry_seconds`, default `300`, range `[30, 3600]`).
- The safety engine checks `now < expiresAt` at the moment of use, not at
  issuance. A token that was valid at 0 s but is presented at 301 s is
  expired.
- Expired tokens are **not** automatically transitioned to `expired` in the
  store; the transition happens lazily on read. This avoids a background
  sweeper and is safe because the expiry check is always done at use time.

### 3.4 Revocation

- A pending or approved (but not yet consumed) token can be **revoked**
  by the Tauri app calling a future `approval.revoke` method (Phase 2).
- In Phase 1, revocation is implicit: the Tauri app closes its IPC
  connection, which causes the Core to mark all approvals issued by that
  connection as `revoked`.
- A `revoked` token is rejected with `approval_rejected`.

### 3.5 Token Issuance (Mint)

Only the **Tauri desktop app** can issue approval tokens, via the
`approval.respond` method:

1. Core emits `event.approval.required` to all connected clients.
2. The Tauri app displays the approval request to the user in its UI.
3. The user clicks **Approve** or **Reject**.
4. The Tauri app calls `approval.respond { approvalId, approved: true }`.
5. The Core creates a token with `state: approved`, `issuedBy: "tauri-ui"`,
   and the configured expiry.
6. The Core emits `event.approval.resolved`.

The MCP server **cannot** call `approval.respond` with `approved: true`
in a way that bypasses the Tauri UI. The MCP server is a different IPC
client; its `approval.respond` calls are logged but do not mint tokens —
they are informational only. The token minting path is exclusively the
Tauri app's in-process call (the Tauri app links `droidfoundry-core`
directly; it does not go through the IPC pipe for approval minting).

---

## 4. Fail-Closed Behavior Rules

The safety engine follows a strict fail-closed policy:

| Condition | Behavior |
|---|---|
| Unknown / unregistered serial | **Reject** — `device_not_found` |
| Serial not in safety policy allowlist | **Reject** — `device_not_authorized` |
| Device state is not `online` | **Reject** — `device_not_ready` |
| Operation class is D and no approval token is provided | **Reject** — `approval_required` |
| Approval token `operation` does not match request | **Reject** — `approval_wrong_device` (the error code name is retained from Phase 0; it covers both device and operation mismatch) |
| Approval token `targetSerial` does not match request | **Reject** — `approval_wrong_device` |
| Approval token expired or consumed | **Reject** — `approval_expired` |
| Approval token state is `rejected` | **Reject** — `approval_rejected` |
| Safety engine is uninitialized / not loaded | **Reject all non-RO operations** — `internal_error` with context `{"reason": "safety_engine_not_loaded"}` |
| Safety policy file is missing or corrupt | **Reject all operations except RO** — the Core logs a critical error and continues serving read-only queries; the Tauri UI shows a banner "Safety policy unavailable — destructive operations disabled" |

**RO operations are not affected by safety policy failures.** Read-only
methods continue to work even when the policy file is unreadable, because
they cannot modify state. This is an intentional exception to the
fail-closed rule, documented here so it is not mistaken for a gap.

---

## 5. Default Policy

The default safety policy (shipped with the Core; no user configuration
required) is:

```json
{
  "device_allowlist": [],
  "allowlist_mode": "emulator_only",
  "destructive_requires_approval": true,
  "approval_expiry_seconds": 300,
  "shell_restriction": "no_unrestricted_shell",
  "maestro_flow_restriction": "emulator_serials_only"
}
```

| Field | Default | Meaning |
|---|---|---|
| `device_allowlist` | `[]` | No physical devices are authorized by default |
| `allowlist_mode` | `"emulator_only"` | Any serial matching the emulator pattern (`emulator-*`) is in-scope; all others are rejected |
| `destructive_requires_approval` | `true` | All D-class operations require a valid approval token |
| `approval_expiry_seconds` | `300` | Tokens expire after 5 minutes |
| `shell_restriction` | `"no_unrestricted_shell"` | No raw ADB shell string is exposed to clients; only typed, catalogued operations |
| `maestro_flow_restriction` | `"emulator_serials_only"` | `maestro.run_flow` targets emulator serials only unless physical opt-in is active |

**Physical devices are not in the allowlist by default.** A request
targeting a serial that does not match `emulator-*` is rejected with
`device_not_authorized` before any approval check is performed.

---

## 6. Physical Device Opt-In Process

Physical device access is **off by default** and requires an explicit,
two-step user action:

### Step 1 — Configuration

The user edits `~/.droidfoundry/config.toml` (or the Tauri Settings UI):

```toml
[safety]
allowlist_mode = "explicit"      # was "emulator_only"
device_allowlist = [
  "R5CR72XABCDE",   # physical phone serial
  "emulator-5554"   # emulator explicitly re-added
]
```

- `allowlist_mode = "explicit"` means **only** the serials in
  `device_allowlist` are accepted. Everything else is rejected.
- Emulator serials must be **re-added** to the allowlist when switching
  from `emulator_only` to `explicit` mode; the two modes are not
  cumulative.

### Step 2 — UI Confirmation

After the config is saved, the Tauri app detects that `allowlist_mode`
has changed to `explicit` and shows a **physical device risk notice**
dialog:

> **Physical devices are now accessible.**
> The following physical devices are in the allowlist:
> `R5CR72XABCDE`
>
> Operations on these devices have the same effect as on a real phone:
> app installation, data wipe, and reboot can affect your personal data
> and device state. Destructive operations still require an approval
> token.
>
> [ I understand — Enable ]   [ Cancel ]

- **Enable** writes a `physical_opt_in_acknowledged_at` timestamp to the
  config and activates the explicit allowlist.
- **Cancel** reverts `allowlist_mode` to `emulator_only` and clears
  `device_allowlist`.
- The acknowledgment timestamp is recorded in the audit log.

### Ongoing

- Each time the Core starts with `allowlist_mode = "explicit"`, the Tauri
  app re-displays a **brief** physical-device banner (not the full dialog)
  reminding the user that physical devices are in the allowlist.
- `approval.respond` for a physical device serial additionally displays
  the device's `androidVersion` and `apiLevel` in the approval dialog so
  the user can verify they are approving the correct device.

---

## 7. Approval State Machine

```
            ┌─────────────────────────────────────────────────────┐
            │                                                     │
            ▼                                                     │
   ┌──────────────┐   approval.respond   ┌──────────────────┐    │
   │  not_required │◄────────────────────│    approved       │    │
   │   (RO / NDW)  │  (no approval needed)│  (state=approved) │    │
   └──────────────┘                    └────────┬─────────┘    │
                                                 │             │
            ┌────────────────────────────────────┤             │
            │                                    │             │
            ▼                                    ▼             │
   ┌──────────────┐   approval.respond   ┌──────────────────┐ │
   │   pending     │─────────────────────►│   rejected       │ │
   │ (state=pending│  approved: false     │ (state=rejected) │ │
   │  or no token) │                      └──────────────────┘ │
   └──────┬───────┘                                            │
          │                                                     │
          │  approval.respond                                  │
          │  approved: true                                     │
          │                                                     │
          ▼                                                     │
   ┌──────────────┐  token consumed  ┌──────────────────┐     │
   │   approved   │─────────────────►│   consumed       │     │
   │ (state=approved│                 │ (state=consumed) │     │
   │  + valid)     │                  └──────────────────┘     │
   └──────┬───────┘                                           │
          │                                                     │
          │  now >= expiresAt                                  │
          ▼                                                     │
   ┌──────────────┐   implicit   ┌──────────────────┐          │
   │   expired     │─────────────►│   expired        │──────────┘
   │ (state=pending │  on read     │ (state=expired)  │  (lazy
   │  past expiry)  │              └──────────────────┘   transition)
   └──────────────┘
```

### 7.1 State Definitions

| State | Meaning | Transitioned To | By |
|---|---|---|---|
| `not_required` | Operation is RO or NDW; no approval record exists | *(terminal for this request)* | — |
| `pending` | D-class operation; no approval token has been issued, or a token has been issued but not yet responded to | `approved` | Tauri calls `approval.respond(approved: true)` |
| `pending` | (as above) | `rejected` | Tauri calls `approval.respond(approved: false)` |
| `pending` | (as above) | `expired` | Lazy transition on read when `now >= expiresAt` |
| `approved` | Token issued; valid for one use against `operation` + `targetSerial` before `expiresAt` | `consumed` | Safety engine applies the token to a request |
| `approved` | (as above) | `expired` | Lazy transition when `now >= expiresAt` |
| `approved` | (as above) | `revoked` | Tauri disconnect or future `approval.revoke` |
| `rejected` | Approval explicitly denied | *(terminal)* | — |
| `expired` | Token past expiry or consumed after expiry | *(terminal)* | — |
| `consumed` | Token applied once | *(terminal)* | — |
| `revoked` | Token revoked before use | *(terminal)* | — |

### 7.2 Transition Invariants

1. **No token is minted for a `rejected` or `expired` state.** A request in
   those states receives `approval_rejected` or `approval_expired`
   respectively; a new approval cycle must start with a fresh
   `event.approval.required`.
2. **`consumed` is terminal.** A token that has been applied cannot be
   re-approved. The caller must request a new approval.
3. **Lazy expiry is safe.** The transition from `pending`/`approved` to
   `expired` happens on the next read of the token record. No background
   timer is required because the safety engine always checks
   `now < expiresAt` at use time regardless of the stored `state`.
4. **Revocation applies only to `pending` and `approved` states.** A
   `consumed` or `rejected` token cannot be revoked (it is already
   terminal).
5. **The state machine is per-approval-record.** Two concurrent
   destructive operations on the same device produce two separate
   approval records; there is no "approve all wipe operations for this
   device" — each operation is individually approved.

### 7.3 Error Codes Emitted by the Safety Engine

| Trigger | Error Code | Retryable |
|---|---|---|
| D-class op, no approval record | `approval_required` | No (user must approve first) |
| Token `state = rejected` | `approval_rejected` | No |
| Token `state = expired` or `now >= expiresAt` | `approval_expired` | No (request a new approval) |
| Token `state = consumed` | `approval_expired` | No |
| Token `state = revoked` | `approval_rejected` | No |
| Token `targetSerial` ≠ request serial | `approval_wrong_device` | No (request approval for the correct device) |
| Token `operation` ≠ request method | `approval_wrong_device` | No |
| Device serial not in allowlist | `device_not_authorized` | No (until config changed) |
| Device serial not in registry | `device_not_found` | Yes (device may appear later) |
| Device state ≠ `online` | `device_not_ready` | Yes (poll) |

---

## 8. Audit Logging

Every safety engine decision is written to the job store (SQLite,
`droidfoundry-config`):

| Field | Description |
|---|---|
| `timestamp` | ISO-8601 UTC |
| `method` | The request method |
| `target_serial` | Device serial |
| `operation_class` | RO / NDW / D |
| `decision` | `allowed`, `rejected_approval`, `rejected_device`, `rejected_state`, `expired`, `consumed_ok` |
| `approval_id` | Set if an approval token was involved |
| `client_id` | The IPC `clientId` from `system.hello`, or `"tauri-in-process"` |
| `result` | `success`, `error:<code>` |

- Audit log entries are **append-only**; no update or delete path.
- The Tauri app's **Jobs / History** tab surfaces destructive operation
  audit entries with their approval state.
- Retention: audit entries are kept for the lifetime of the job store;
  `droidfoundry-artifacts` retention policy (default 30 days) applies to
  artifact blobs, not to audit rows.

---

## 9. Configuration Reference

`~/.droidfoundry/config.toml` — safety section:

```toml
[safety]
# "emulator_only" (default) | "explicit" | "all"
# "all" disables the allowlist check — NOT recommended; documented for
# air-gapped CI environments only.
allowlist_mode = "emulator_only"

# Populated when allowlist_mode = "explicit".
# Emulator serials in emulator_only mode do NOT need to be listed here.
device_allowlist = []

# Destructive operations require an approval token.
# Set to false to allow D-class ops without approval — NOT recommended.
destructive_requires_approval = true

# Approval token lifetime in seconds. Range: [30, 3600].
approval_expiry_seconds = 300

# Restrict ADB shell to typed catalogued operations.
# "no_unrestricted_shell" (default) | "typed_only" | "unrestricted"
# "unrestricted" disables this check — NOT recommended.
shell_restriction = "no_unrestricted_shell"

# Restrict maestro.run_flow to emulator serials.
# "emulator_serials_only" (default) | "any_serial"
maestro_flow_restriction = "emulator_serials_only"
```

- The Core validates the config on startup; an invalid value falls back to
  the default for that field and logs a warning (fail-closed for safety
  fields: an unrecognized `allowlist_mode` is treated as `"emulator_only"`).
- The Tauri Settings UI writes to this file and then calls
  `system.reload_config` to apply changes without a restart.

---

## 10. Interaction with IPC Protocol

- The MCP client sends a D-class request with an `approvalToken` field:
  ```json
  {
    "id": "req-0042",
    "method": "emulator.wipe_data",
    "params": { "serial": "emulator-5554", "confirmed": true, "approvalToken": "a1b2c3d4...:f3e2d1c0..." }
  }
  ```
- The Core's safety engine validates the token **before** dispatching to
  the execution layer.
- On rejection, the response is a standard error envelope (see
  `IPC_PROTOCOL.md` § 5.3).
- `event.approval.required` and `event.approval.resolved` are pushed to
  all connected clients (see `EVENT_MODEL.md` § Approval Events).

---

## 11. Related Documents

| Document | Relationship |
|---|---|
| `docs/architecture/IPC_PROTOCOL.md` | Message envelope, error codes, event push semantics |
| `docs/architecture/COMPONENT_BOUNDARIES.md` | Boundary 4 — safety engine position in the request path |
| `docs/security/THREAT_MODEL.md` | T-03, T-04, T-05 — threats addressed by this model |
| `docs/architecture/EVENT_MODEL.md` | Approval event catalog (`event.approval.required`, `event.approval.resolved`) |
| `docs/architecture/SYSTEM_OVERVIEW.md` | Safety model summary in § "Safety Model" |
