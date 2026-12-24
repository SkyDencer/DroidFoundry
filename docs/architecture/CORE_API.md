# DroidFoundry — Core API Specification

**Status:** Phase 1 — Baseline  
**Version:** `core-api/v1`  
**Transport:** JSON-line over named pipe (Windows) / UDS (Unix)

---

## Transport

| Platform | Endpoint |
|---|---|
| Windows | `\\.\pipe\droidfoundry-core-{pid}` |
| Unix | `/tmp/droidfoundry-core-{uid}.sock` |

- Line-delimited JSON (one message per line)
- No HTTP framing; pure message streaming
- Server: Rust Core process
- Client: MCP server, Tauri app, CLI

---

## Message Envelope

### Request
```json
{
  "id": "req-<uuid>",
  "method": "<category>.<action>",
  "params": { ... }
}
```

### Response (success)
```json
{
  "id": "req-<uuid>",
  "result": { ... }
}
```

### Response (error)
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

### Event (pushed from server)
```json
{
  "type": "event.<category>.<name>",
  "version": 1,
  "ts": "2026-12-24T14:00:00Z",
  "payload": { ... }
}
```

---

## Error Codes

| Code | Meaning | Retryable |
|---|---|---|
| `invalid_input` | Malformed or missing parameters | No |
| `unsupported_operation` | Operation not available on this platform/provider | No |
| `device_not_found` | Serial not in registry | No |
| `device_not_ready` | Device exists but not in usable state | Yes (poll) |
| `device_not_authorized` | Device not in safety policy allowlist | No |
| `permission_denied` | Operation exceeds caller's permission level | No |
| `approval_required` | Destructive operation; approval token needed | No |
| `approval_expired` | Approval token has expired | No |
| `approval_rejected` | Approval explicitly denied | No |
| `approval_wrong_device` | Approval issued for a different device | No |
| `tool_unavailable` | Required external tool not installed | No |
| `process_failed` | External process exited with error | Yes |
| `timeout` | Operation exceeded time limit | Yes |
| `cancelled` | Operation cancelled by caller | No |
| `resource_exhausted` | System resources insufficient | No |
| `internal_error` | Unhandled internal failure | No |

---

## Method Catalog

### Environment

| Method | Params | Result |
|---|---|---|
| `environment.get_status` | `{}` | `{ sdk: SdkInfo, adb: AdbInfo, emulators: AvdInfo[], tools: ToolStatus[] }` |
| `environment.check_dependencies` | `{}` | `{ missing: string[], satisfied: string[] }` |
| `environment.get_sdk_info` | `{}` | `{ path, platforms: string[], buildTools: string[], licenses: LicenseStatus[] }` |

### Devices

| Method | Params | Result |
|---|---|---|
| `device.list` | `{ includeOffline?: bool }` | `{ devices: DeviceInfo[] }` |
| `device.get_info` | `{ serial: string }` | `DeviceInfo` |
| `device.select` | `{ serial: string }` | `{ selected: string }` |
| `device.get_state` | `{ serial: string }` | `{ state: "offline"|"online"|"unauthorized"|"boot"|"recovery" }` |

### Emulators

| Method | Params | Result |
|---|---|---|
| `emulator.list` | `{}` | `{ avds: AvdInfo[] }` |
| `emulator.get_info` | `{ avdName: string }` | `AvdDetail` |
| `emulator.start` | `{ avdName, headless?: bool, extraArgs?: string[] }` | `{ jobId: string }` |
| `emulator.stop` | `{ serial: string }` | `{ jobId: string }` |
| `emulator.restart` | `{ serial: string }` | `{ jobId: string }` |
| `emulator.wait_until_ready` | `{ serial: string, timeoutSec: number }` | `{ ready: bool, bootTimeSec: number }` |
| `emulator.create` | `{ name, image, apiLevel, ramMb, diskMb, arch }` | `{ jobId: string }` |
| `emulator.delete` | `{ name, confirmed: true }` | `{ jobId: string }` |
| `emulator.wipe_data` | `{ serial, confirmed: true }` | `{ jobId: string }` |

### Applications

| Method | Params | Result |
|---|---|---|
| `app.list` | `{ serial: string }` | `{ packages: AppInfo[] }` |
| `app.install` | `{ serial, apkPath }` | `{ jobId: string }` |
| `app.uninstall` | `{ serial, packageName, confirmed: true }` | `{ jobId: string }` |
| `app.launch` | `{ serial, packageName, activity?: string }` | `{ result: string }` |
| `app.terminate` | `{ serial, packageName }` | `{ result: string }` |
| `app.get_info` | `{ serial, packageName }` | `AppInfo` |
| `app.clear_data` | `{ serial, packageName, confirmed: true }` | `{ jobId: string }` |

### UI

| Method | Params | Result |
|---|---|---|
| `ui.get_hierarchy` | `{ serial }` | `{ xml: string, screenshotArtifactId?: string }` |
| `ui.find_elements` | `{ serial, selector: UiSelector }` | `{ elements: UiElement[] }` |
| `ui.tap` | `{ serial, x?, y?, elementId?, contentDescription? }` | `{ verified: bool, artifactId?: string }` |
| `ui.long_press` | `{ serial, x?, y?, elementId?, durationMs: number }` | `{ verified: bool }` |
| `ui.swipe` | `{ serial, fromX, fromY, toX, toY, durationMs }` | `{ verified: bool }` |
| `ui.scroll` | `{ serial, direction: "up"|"down"|"left"|"right", steps?: number }` | `{ verified: bool }` |
| `ui.input_text` | `{ serial, text: string }` | `{ verified: bool }` |
| `ui.press_key` | `{ serial, key: string }` | `{ verified: bool }` |
| `ui.take_screenshot` | `{ serial }` | `{ artifactId: string }` |

### Automation

| Method | Params | Result |
|---|---|---|
| `automation.get_providers` | `{}` | `{ providers: ProviderInfo[] }` |
| `automation.get_capabilities` | `{ providerId: string }` | `{ capabilities: string[] }` |
| `automation.start_session` | `{ serial, providerId, targetApp?: string }` | `{ sessionId: string }` |
| `automation.observe` | `{ sessionId }` | `{ observation: UiObservation }` |
| `automation.execute_action` | `{ sessionId, action: AutomationAction }` | `{ result: ActionResult }` |
| `automation.end_session` | `{ sessionId }` | `{ completed: bool }` |

### Maestro

| Method | Params | Result |
|---|---|---|
| `maestro.list_flows` | `{ flowDir?: string }` | `{ flows: FlowInfo[] }` |
| `maestro.validate_flow` | `{ flowPath: string }` | `{ valid: bool, errors: string[] }` |
| `maestro.run_flow` | `{ flowPath, serial?, timeoutSec? }` | `{ jobId: string }` |
| `maestro.get_run_status` | `{ jobId: string }` | `JobStatus` |
| `maestro.get_report` | `{ jobId: string }` | `{ reportArtifactId, screenshotArtifactIds: string[] }` |

### Logs and Diagnostics

| Method | Params | Result |
|---|---|---|
| `logcat.read` | `{ serial, bufferSize: number, filter?: LogFilter }` | `{ lines: string[], artifactId?: string }` |
| `logcat.search` | `{ serial, pattern: string, since?: string }` | `{ matches: LogEntry[], artifactId?: string }` |
| `diagnostics.collect` | `{ serial, includeLogcat: bool, includeScreenshot: bool }` | `{ bundleArtifactId: string }` |
| `diagnostics.get_report` | `{ bundleArtifactId: string }` | `DiagnosticReport` |

### Artifacts

| Method | Params | Result |
|---|---|---|
| `artifact.list` | `{ type?: string, jobId?: string }` | `{ artifacts: ArtifactMetadata[] }` |
| `artifact.get_metadata` | `{ artifactId: string }` | `ArtifactMetadata` |
| `artifact.export` | `{ artifactId, destPath?: string }` | `{ path: string }` |

### Jobs

| Method | Params | Result |
|---|---|---|
| `job.get` | `{ jobId: string }` | `JobDetail` |
| `job.list` | `{ status?: JobStatus, limit?: number }` | `{ jobs: JobSummary[] }` |
| `job.cancel` | `{ jobId: string }` | `{ cancelled: bool }` |
| `job.get_progress` | `{ jobId: string }` | `{ state: JobState, progress: number, currentStep?: string }` |

### Approvals

| Method | Params | Result |
|---|---|---|
| `approval.list_pending` | `{}` | `{ approvals: ApprovalPending[] }` |
| `approval.get` | `{ approvalId: string }` | `ApprovalDetail` |
| `approval.respond` | `{ approvalId, approved: bool }` | `{ result: "approved"|"rejected" }` |

---

## Data Types

### DeviceInfo
```json
{
  "serial": "emulator-5554",
  "type": "emulator",
  "androidVersion": "14",
  "apiLevel": 34,
  "arch": "x86_64",
  "screenWidthPx": 1080,
  "screenHeightPx": 1920,
  "state": "online",
  "avdName": "Pixel_8_API_34",
  "lastSeen": "2026-12-24T14:00:00Z",
  "capabilities": ["adb", "uiautomator", "logcat"]
}
```

### JobDetail
```json
{
  "id": "job-abc123",
  "type": "maestro.run_flow",
  "state": "running",
  "createdAt": "2026-12-24T14:00:00Z",
  "startedAt": "2026-12-24T14:00:02Z",
  "targetSerial": "emulator-5554",
  "progress": 0.45,
  "currentStep": "Step 3/7: Tap login button",
  "artifacts": ["art-001", "art-002"],
  "error": null
}
```

### UiSelector
```json
{
  "text": "Login",
  "contentDescription": "Login button",
  "resourceId": "com.example:id/login_btn",
  "class": "android.widget.Button",
  "matchType": "exact",
  "withinScrollable": true
}
```
