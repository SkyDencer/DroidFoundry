# DroidFoundry — IPC Protocol Specification

**Status:** Phase 1 — Baseline
**Version:** `ipc/v1`
**Transport:** JSON-line over named pipe (Windows) / Unix domain socket (Unix)

---

## 1. Scope and Applicability

This document specifies the wire protocol used between the Rust Core process and its
local clients:

| Client | Entry Point | Notes |
|---|---|---|
| MCP server (`apps/mcp-server`) | Named pipe / UDS | One connection per MCP process |
| Tauri desktop app (`apps/desktop`) | Named pipe / UDS | Opens on app start; holds for session |
| CLI (future) | Named pipe / UDS | One-shot or persistent |

The protocol is **not** network-accessible. There is no TLS, no authentication, and
no multi-user support — see `docs/security/THREAT_MODEL.md` § IPC Security.

---

## 2. Endpoints

### 2.1 Pipe Naming

| Platform | Pattern | Example |
|---|---|---|
| Windows | `\\.\pipe\droidfoundry-core-{pid}` | `\\.\pipe\droidfoundry-core-12345` |
| Unix (Linux/macOS) | `/tmp/droidfoundry-core-{uid}.sock` | `/tmp/droidfoundry-core-1000.sock` |

- `{pid}` / `{uid}` is resolved at Core startup.
- The Core creates the endpoint at boot and **removes** it on clean shutdown.
- A stale Unix socket file from a crashed Core is detected by the Core on startup
  (connect + version probe; if no valid response within 5 s, unlink and rebind).
- Windows named pipes are auto-removed when the last handle closes; no cleanup needed.

### 2.2 Endpoint Ownership

- Only the Core process **binds** the endpoint.
- Clients **connect** to it.
- A second Core instance for the same `{pid}`/`{uid}` will fail to bind and exit
  with a logged error — there is no multiplexer.

---

## 3. Connection Lifecycle

```
Client                                    Core
  │                                         │
  │── connect (pipe / UDS) ────────────────▶│
  │  (immediately send version hello)       │
  │── {hello} ─────────────────────────────▶│
  │                                         │
  │◀─────────────── {hello.ack} ────────────│
  │  (includes negotiated version,          │
  │   supported method prefixes,           │
  │   event version, size limits)           │
  │                                         │
  │── {request} … (N in-flight allowed) ──▶│
  │◀─── {response} / {event} … ────────────│
  │                                         │
  │── {bye} ──────────────────────────────▶│  (graceful close)
  │◀────────────── {bye.ack} ──────────────│
  │  (close fd)                             │
```

### 3.1 Hello / Version Negotiation

The **first** message on a new connection MUST be a `hello` request from the client:

```json
{"id": "hello", "method": "system.hello", "params": {"minVersion": 1, "maxVersion": 1, "clientName": "mcp-server", "clientId": "<uuid>"}}
```

The Core responds with a `hello.ack`:

```json
{
  "id": "hello",
  "result": {
    "negotiatedVersion": 1,
    "coreVersion": "0.1.0",
    "methods": ["device.*", "emulator.*", "app.*", "ui.*", "automation.*", "maestro.*", "logcat.*", "diagnostics.*", "artifact.*", "job.*", "approval.*", "system.*"],
    "eventVersions": [1],
    "maxMessageBytes": 1048576,
    "maxInflightRequests": 32
  }
}
```

- If the client's `[minVersion, maxVersion]` range does not intersect the Core's
  supported range, the Core responds with an error
  `{"code": "version_mismatch"}` and **closes** the connection.
- The `negotiatedVersion` field is used by the client to decide which method/field
  shapes to use.
- No requests are accepted before `hello.ack` is received; the Core closes the
  connection if the first message is not `system.hello`.

### 3.2 Graceful Close

- Client sends `{"id": "bye", "method": "system.bye", "params": {}}`.
- Core responds `{"id": "bye", "result": {"closed": true}}` and then closes the
  pipe/socket.
- In-flight requests at close time receive a `{"code": "connection_closed"}` error
  so the client's correlation map can be unwound without hanging.

### 3.3 Abrupt Close

- If the Core crashes, the pipe/socket closes. The client detects this on the next
  read (EOF) and marks all in-flight requests as failed with `connection_lost`.
- If the client process exits, the Core detects EOF and frees the connection's
  subscription state (events, approvals).

---

## 4. Message Framing

- One JSON object per **line** (terminated by `\n`, 0x0A).
- UTF-8 encoded. No other delimiters. No length-prefixed frames.
- A single JSON message MUST NOT exceed **1 MiB** (1 048 576 bytes) — enforced on
  both sides. Lines longer than the limit are rejected with `message_too_large`.
- Empty lines are ignored (clients may use them for keepalive or log flushing).
- Invalid JSON on a line produces a **connection-level** error: the Core responds
  with an unsolicited `error` message (no `id` correlation) and closes the
  connection. There is no per-message recovery.

```
┌──────────────────────────────────────────────────────────┐
│  {"id":"req-001","method":"device.list","params":{}}    │
  {"id":"req-001","result":{"devices":[...]}}              │
└──────────────────────────────────────────────────────────┘
        one JSON object per line
```

### 4.1 Max In-Flight Requests

- The Core allows up to **32** outstanding (unresponded) requests per connection.
- A 33rd request while 32 are pending produces `{"code": "too_many_inflight",
  "retryable": true}` and is **not** queued.
- The limit is advisory for clients; the Core is the enforcing side.

---

## 5. Message Envelope (Full Reference)

All messages are JSON objects. The `kind` of message is inferred from the fields
present.

### 5.1 Request (client → Core)

```json
{
  "id": "req-<uuid-v4>",
  "method": "<category>.<action>",
  "params": { ... }
}
```

| Field | Type | Required | Notes |
|---|---|---|---|
| `id` | string | yes | Client-generated UUID v4, prefixed `req-`. Must be unique per connection. |
| `method` | string | yes | Dotted method name, e.g. `device.list`. |
| `params` | object | yes (may be `{}`) | Method-specific parameters per the method catalog. |

### 5.2 Success Response (Core → client)

```json
{
  "id": "req-<uuid>",
  "result": { ... }
}
```

- `id` **must** echo the request's `id` exactly.
- `result` is the method-specific payload (see `CORE_API.md` method catalog).

### 5.3 Error Response (Core → client)

```json
{
  "id": "req-<uuid>",
  "error": {
    "code": "<stable_error_code>",
    "message": "Human-readable description",
    "context": { ... },
    "retryable": false
  }
}
```

- `error.code` is a stable machine-readable identifier (see `CORE_API.md` error
  table). Clients MUST key logic on `code`, not `message`.
- `error.context` is an optional free-form object with additional structured
  detail (e.g. `{ "serial": "emulator-5554", "state": "offline" }`).
- `error.retryable` is a boolean hint. `true` means the same request with the
  same parameters may succeed later (e.g. device is still booting). `false`
  means retrying will produce the same error without a state change.

### 5.4 Unsolicited Error (Core → client)

An error message **without** an `id` field is a connection-level or event-level
error not tied to a specific request:

```json
{
  "error": {
    "code": "message_too_large",
    "message": "Line exceeded 1 MiB limit",
    "context": {},
    "retryable": false
  }
}
```

The Core follows this message by **closing** the connection.

### 5.5 Event (Core → client, pushed)

```json
{
  "type": "event.<category>.<name>",
  "version": 1,
  "ts": "2026-12-24T14:00:00Z",
  "payload": { ... }
}
```

- Events have **no** `id` field — they are not correlated to a request.
- `ts` is ISO-8601 UTC.
- The event catalog and payload shapes are defined in `EVENT_MODEL.md`.

---

## 6. Request/Response Correlation

- The **client** is responsible for generating a unique `id` for every request it
  sends on a given connection.
- The Core echoes `id` verbatim in the corresponding success or error response.
- Clients MUST maintain an in-flight map: `{ id → pending request + deadline }`.
- If a response with an unknown `id` arrives, the client **MUST** log a warning
  and discard it — the Core never fabricates `id`s.
- A request that receives no response within its caller-supplied deadline (or
  the client's global timeout, default 60 s for non-job methods) is treated as
  `timeout`. The Core does **not** proactively time out individual requests;
  clients enforce their own deadlines.
- For long-running operations the Core returns a `jobId` immediately and the
  client polls `job.get` / subscribes to `event.job.*` — the request itself
  completes quickly.

### 6.1 Retrying

- Only errors with `"retryable": true` should be retried, and only with an
  exponential backoff (base 500 ms, max 5 s, jitter ±20 %).
- After 3 consecutive retries with the same error code, stop and surface the
  error to the user.

---

## 7. Event Push Semantics

- Events are **pushed** by the Core to **all** connected clients that have
  completed `hello`.
- There is **no** per-client event subscription: the Core pushes the full event
  stream to every open connection. Clients filter locally.
- Events are **fire-and-forget**: no delivery acknowledgement, no retransmission.
  A client that misses events (network hiccup is not possible — local pipe; but
  a client that was briefly blocked on a read may miss a burst) **MUST** call
  the corresponding `*.list` / `*.get_state` method to resync.
- The Core drops events for a connection if the client's read buffer is full
  (back-pressure, see § 8). Dropped events are **not** logged individually; a
  connection-level `events_dropped` counter is exposed in `system.hello`'s
  `hello.ack` result only as a diagnostic.
- Event ordering: events are delivered to each connection in the order the Core
  emitted them. There is no global ordering across connections (each connection
  has its own FIFO).
- `job.progress` is throttled to at most 1 event/sec per job. `device.state_changed`
  may be frequent during boot; clients should debounce to 500 ms.

---

## 8. Back-Pressure and Flow Control

- Named pipes (Windows) and Unix sockets have **kernel-level** buffers.
- The Core's write to a connection is **asynchronous** and bounded:
  - If the kernel write buffer is full, the Core's event publisher **waits**
    (with a 2 s deadline) before dropping the event for that connection.
  - After 2 s of sustained back-pressure, the Core logs
    `connection_slow_client` and **drops subsequent events** for that
    connection until the client drains. Requests still complete normally.
- The Core does **not** block a request response because of event back-pressure;
  requests and events share the same pipe, but the write path prioritizes
  request responses over events.
- Clients should read continuously; idle reads of more than 5 minutes are
  detected by the Core's keepalive (the Core sends a `ping` every 30 s; the
  client must not block the reader for longer than the 2 s event-drop window
  sustained).

---

## 9. Error Handling Summary

| Error Code | Trigger | Retryable |
|---|---|---|
| `invalid_input` | Malformed / missing params | No |
| `unsupported_operation` | Method or provider not available on this platform | No |
| `device_not_found` | Serial not in registry | No |
| `device_not_ready` | Device exists but not usable (booting, offline, unauthorized) | Yes (poll) |
| `device_not_authorized` | Device not in safety policy allowlist | No |
| `permission_denied` | Operation exceeds caller's permission level | No |
| `approval_required` | Destructive op; approval token needed | No |
| `approval_expired` | Approval token has expired | No |
| `approval_rejected` | Approval explicitly denied | No |
| `approval_wrong_device` | Approval issued for a different device | No |
| `tool_unavailable` | Required external tool not installed | No |
| `process_failed` | External process exited with error | Yes |
| `timeout` | Operation exceeded time limit | Yes |
| `cancelled` | Operation cancelled by caller | No |
| `resource_exhausted` | System resources insufficient | No |
| `internal_error` | Unhandled internal failure | No |
| `message_too_large` | Message exceeded 1 MiB limit | No (connection closed) |
| `version_mismatch` | hello range not compatible with Core | No (connection closed) |
| `connection_closed` | In-flight request at graceful close | No |
| `connection_lost` | In-flight request at abrupt close | No (reconnect) |

- Unknown method names produce `unsupported_operation` (not `invalid_input`),
  because the method itself is not a parameter.
- The Core NEVER returns a bare string as `message`; it is always part of a
  structured `error` object.

---

## 10. Security Notes

- **Local-only:** The pipe/UDS is bound to the local machine. No network
  exposure. No TLS. No authentication (single-user trust model — the OS user
  that launched the Core is the only caller).
- **No credentials in-band:** The protocol carries no tokens, API keys, or
  passwords. Approval tokens are Core-internal; they are not transmitted
  through the IPC channel as credentials — the Core validates them locally.
- **Message size limit:** 1 MiB per line prevents memory exhaustion from a
  malicious or buggy local client.
- **No arbitrary command execution through IPC:** Method names are a fixed
  catalog (validated server-side). Params are schema-validated per method.
  There is no `shell.execute` or `raw.adb` method.
- **Stale socket (Unix):** A crash can leave a `.sock` file behind. The Core
  must handle this on startup (connect-probe → unlink → rebind). Clients should
  not attempt to unlink the socket themselves.
- See `docs/security/THREAT_MODEL.md` § IPC Security for the full threat analysis
  including pipe impersonation on Windows and UFS symlink attacks on Unix.

---

## 11. Versioning and Compatibility

- `negotiatedVersion` is the protocol major version. Currently `1`.
- Adding new fields to existing result payloads is **minor** and does not
  bump the version.
- Renaming or removing fields, changing method semantics, or adding
  destructive operations without approval is a **major** bump and requires
  range negotiation (client sends `[minVersion, maxVersion]`).
- Event payload changes that break existing consumers bump the event's
  `version` field (see `EVENT_MODEL.md` § Versioning).
- The Core MUST support at least the previous major version during the
  transition window (one release cycle).

---

## 12. Wire Protocol Diagram (Full Example)

```
Client (mcp-server)                          Core
  │                                             │
  │── connect (\\.\pipe\droidfoundry-core-12345)▶│
  │                                             │
  │── {"id":"hello","method":"system.hello",   │
  │      "params":{"minVersion":1,"maxVersion":1,
  │                 "clientName":"mcp-server",
  │                 "clientId":"a1b2c3d4"}}    │
  │                                             │
  │◀─ {"id":"hello","result":{                 │
  │      "negotiatedVersion":1,                │
  │      "coreVersion":"0.1.0",                │
  │      "methods":["device.*","emulator.*"],  │
  │      "eventVersions":[1],                  │
  │      "maxMessageBytes":1048576,            │
  │      "maxInflightRequests":32              │
  │   }}                                       │
  │                                             │
  │── {"id":"req-001","method":"device.list",  │
  │      "params":{"includeOffline":true}}      │
  │                                             │
  │◀─ {"id":"req-001","result":{               │
  │      "devices":[{"serial":"emulator-5554", │
  │                   "state":"online", ...}]}}│
  │                                             │
  │◀─ {"type":"event.emulator.ready",          │
  │      "version":1,                          │
  │      "ts":"2026-12-24T14:00:02Z",          │
  │      "payload":{"serial":"emulator-5554",  │
  │                 "avdName":"Pixel_8_API_34",│
  │                 "bootTimeSec":42}}         │
  │                                             │
  │── {"id":"req-002","method":"emulator.start"│
  │      "params":{"avdName":"Pixel_8_API_34"}}│
  │                                             │
  │◀─ {"id":"req-002","result":{"jobId":"job-abc"}}
  │                                             │
  │◀─ {"type":"event.job.started",             │
  │      "version":1, "ts":"...",              │
  │      "payload":{"jobId":"job-abc", ...}}   │
  │                                             │
  │── {"id":"bye","method":"system.bye","params":{}}
  │◀─ {"id":"bye","result":{"closed":true}}    │
  │── close fd ─────────────────────────────────▶│
```

---

## 13. Related Documents

| Document | Relationship |
|---|---|
| `CORE_API.md` | Method catalog, data types, error codes (this doc's envelope reference) |
| `EVENT_MODEL.md` | Event type catalog, payload shapes, throttling rules |
| `COMPONENT_BOUNDARIES.md` | Which crate/app owns which side of each boundary |
| `SYSTEM_OVERVIEW.md` | High-level architecture diagram showing IPC position |
| `docs/security/THREAT_MODEL.md` | IPC-specific threats: pipe impersonation, UFS symlink, local-only model |
| `docs/security/PERMISSION_MODEL.md` | Approval token design, operation classification, fail-closed rules |
