# DroidFoundry — Event Model

**Status:** Phase 1  
**Version:** events/v1

---

## Transport

Events are pushed by the Rust Core to all connected clients via the same IPC channel (named pipe / UDS).

Every event message uses this envelope:

```json
{
  "type": "event.<category>.<name>",
  "version": 1,
  "ts": "2026-12-24T14:00:00Z",
  "payload": { ... }
}
```

Events are fire-and-forget from the Core's perspective; clients that miss events should call the corresponding `*.list` or `*.get_state` method to resync.

---

## Event Catalog

### Device Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.device.connected` | `{ serial, deviceInfo }` | ADB detects new/online device |
| `event.device.disconnected` | `{ serial }` | Device offline or removed |
| `event.device.state_changed` | `{ serial, from, to }` | Boot/uncategorized state transition |

### Emulator Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.emulator.starting` | `{ avdName, serial, jobId }` | Emulator process launched |
| `event.emulator.ready` | `{ serial, avdName, bootTimeSec }` | Boot completed (sys.boot_completed=1) |
| `event.emulator.failed` | `{ serial?, avdName, jobId, error }` | Emulator process exited abnormally |
| `event.emulator.stopped` | `{ serial }` | Emulator process terminated (graceful) |

### Job Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.job.created` | `{ jobId, type, targetSerial }` | Job registered |
| `event.job.started` | `{ jobId, startedAt }` | Job moved to Running |
| `event.job.progress` | `{ jobId, progress, currentStep }` | Job emits progress (throttled ≥1/sec) |
| `event.job.completed` | `{ jobId, result, artifactIds }` | Job reached Completed |
| `event.job.failed` | `{ jobId, error, artifactIds }` | Job reached Failed |
| `event.job.cancelled` | `{ jobId }` | Job cancelled by caller |
| `event.job.timeout` | `{ jobId, timeoutSec }` | Job exceeded time limit |
| `event.job.needs_approval` | `{ jobId, approvalId, operation, targetSerial }` | Destructive op pending approval |

### Approval Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.approval.required` | `{ approvalId, operation, targetSerial, expiresAt }` | Job awaiting approval |
| `event.approval.resolved` | `{ approvalId, approved: bool, by }` | Approval responded to |

### Artifact Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.artifact.created` | `{ artifactId, type, jobId?, path }` | New artifact written to disk |

### Test Events

| Event Type | Payload | Trigger |
|---|---|---|
| `event.test.started` | `{ jobId, flowName, serial }` | Maestro flow started |
| `event.test.completed` | `{ jobId, passed: bool, durationSec, reportArtifactId }` | Flow finished |
| `event.test.failed` | `{ jobId, failedStep, error, screenshotArtifactId }` | Flow step failed |

---

## Throttling

- `job.progress` is throttled to at most 1 event per second per job
- `logcat.follow` events are NOT pushed to the event bus; clients must use `logcat.read` polling or a dedicated logcat stream
- `device.state_changed` may be frequent during boot; clients should debounce UI updates to 500 ms

---

## Versioning

- All events carry a `version` field (currently `1`)
- Breaking changes to event payload shapes increment the version
- Clients may subscribe to specific versions or use `>=`
- Unknown event types must be silently ignored (forward compatibility)
