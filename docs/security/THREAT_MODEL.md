# DroidFoundry — Threat Model

**Status:** Phase 1 — Baseline
**Date:** 2026-12-24
**Framework:** STRIDE + asset-based; each threat listed with likelihood, impact,
mitigation, and residual risk.

---

## 0. Assets and Trust Boundaries

### 0.1 Assets

| Asset | Value | Sensitivity |
|---|---|---|
| Android device state (running apps, data, ADB session) | High | High |
| Physical device (user's phone/tablet) | Critical | Critical |
| Emulator state (AVDs, data partitions) | Medium | Medium |
| Artifacts (screenshots, logs, diagnostic bundles) | Medium | Medium |
| Approval state (pending / granted tokens) | High | High |
| Local credentials in config files (GitHub PAT, etc.) | High | High |
| Telemetry data (if enabled) | Low | Low |
| Source control (local working copy) | Medium | Medium |

### 0.2 Trust Boundaries

```
┌─ Untrusted ─────────────────────────────────────────────────────────────┐
│  AI agents / MCP clients (arbitrary code executed by the agent host)  │
│  External tool processes (maestro, scrcpy, adb)                       │
│  Untrusted APKs and Maestro flows on disk                             │
└───────────────────────────────┬────────────────────────────────────────┘
                                │  MCP protocol (stdio / loopback HTTP)
                                │  JSON-line IPC (named pipe / UDS)
┌───────────────────────────────▼────────────────────────────────────────┐
│  Semi-trusted local:  MCP server process, Tauri app process          │
│  (run as the same OS user as the Core; no privilege separation)     │
└───────────────────────────────┬────────────────────────────────────────┘
                                │  in-process API (typed Rust calls)
┌───────────────────────────────▼────────────────────────────────────────┐
│  Trusted:  Rust Core + droidfoundry-safety + process supervisor      │
│  Safety engine is the enforcement point; no path bypasses it.       │
└───────────────────────────────┬────────────────────────────────────────┘
                                │  structured args (Vec<String>), no shell
┌───────────────────────────────▼────────────────────────────────────────┐
│  External tools:  adb, emulator, maestro, scrcpy                     │
│  (untrusted binaries in PATH or SDK; executed as same OS user)       │
└───────────────────────────────┬────────────────────────────────────────┘
                                │  ADB protocol (USB / Wi-Fi / emulator gRPC)
┌───────────────────────────────▼────────────────────────────────────────┐
│  Android devices:  emulators (low risk) + physical devices (high)    │
└────────────────────────────────────────────────────────────────────────┘
```

Key invariant: **the safety engine sits between the semi-trusted IPC layer and
device execution.** No IPC request reaches ADB without passing through
`droidfoundry-safety`. The Tauri app is in-process with the Core and does not
cross an IPC boundary — it is therefore considered part of the trusted tier,
but its Rust commands are still validated (no shell passthrough).

---

## 1. Threat Register

### T-01: Local process impersonation via named pipe (Windows)

**STRIDE:** Spoofing
**Description:** On Windows, any process running as the **same user** can
create a named pipe with the same name (`\\.\pipe\droidfoundry-core-{pid}`)
*before* the Core binds it, causing the Core's bind to fail or, in a TOCTOU
variant, the client to connect to the attacker's pipe instead of the Core's.
Additionally, any local process can open the Core's pipe and send malicious
requests (no authentication).

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — requires a local process to race at startup or run as the same user |
| Impact | **High** — attacker can invoke all Core methods as if they were a legitimate client, including destructive ops that the safety engine would normally gate |
| Mitigation | 1. Core binds the pipe at startup and verifies it is the owner before accepting connections. 2. Pipe security descriptor set to `SECURITY_DESCRIPTOR_REVISION` with an explicit DACL restricting access to the launching user (no `world` access). 3. Core checks that the connecting client's process token matches the expected user (best-effort; Windows does not expose this on named pipes without `CreatePipe` + `SecurityDescriptor`). 4. All destructive operations still require an approval token validated by the safety engine — an impersonating client without a valid token cannot escalate. 5. Document that multi-user / multi-process concurrency is out of scope for v1. |
| Residual risk | **Low** — same-user processes remain a threat; approval tokens bound the blast radius. Documented as a known limitation in `THREAT_MODEL.md`. |

---

### T-02: Unix domain socket symlink / bind race

**STRIDE:** Spoofing
**Description:** On Linux, `/tmp` is world-writable. An attacker can create a
symlink at `/tmp/droidfoundry-core-{uid}.sock` pointing to an attacker-owned
socket before the Core binds. The Core's `bind()` would then create a
*symlink target* socket controlled by the attacker.

| Attribute | Value |
|---|---|
| Likelihood | **Low** — requires same-user race or `/tmp` symlink attack window |
| Impact | **High** — attacker controls the socket; all Core methods available |
| Mitigation | 1. Core uses `unlink(path)` then `bind()` in a critical section (not atomic on Linux; TOCTOU window is small). 2. On bind failure with `EADDRINUSE`, probe the existing socket with `system.hello`; if no valid response within 5 s, unlink and retry. 3. Socket file permissions set to `0600` (owner-only) immediately after bind. 4. Recommend running Core in a dedicated `~/.droidfoundry/` subdirectory with `0700` permissions instead of `/tmp` (configurable in `droidfoundry-config`). |
| Residual risk | **Low** — `0600` + owner-only directory mitigates the primary vector; `/tmp` symlink race remains a small window. |

---

### T-03: Malicious MCP client sending destructive requests without approval

**STRIDE:** Tampering
**Description:** An AI agent (or any MCP client) sends `emulator.wipe_data`,
`app.uninstall`, or `device.reboot` (if added) requests. If the safety engine
is bypassed or misconfigured, these execute on the target device.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — LLM agents may hallucinate or be prompt-injected into issuing destructive commands |
| Impact | **High** — data loss on emulator or (if physical devices are enabled) on the user's phone |
| Mitigation | 1. Safety engine is **fail-closed**: any operation not explicitly classified as read-only or non-destructive-write is treated as destructive. 2. Destructive operations require an approval token that is (a) operation-scoped, (b) device-scoped, (c) time-bounded (default 300 s), and (d) issued only by the Tauri desktop UI (human-in-the-loop). 3. The MCP server cannot mint approval tokens. 4. `emulator.wipe_data` and `app.uninstall` require `confirmed: true` in params **and** a valid approval token. 5. Audit log: every destructive attempt (approved or denied) is written to the job store with timestamp, caller, and target. |
| Residual risk | **Low** — approval tokens bound the window; no approval path exists for the MCP client. |

---

### T-04: Approval token reuse / replay

**STRIDE:** Spoofing
**Description:** An approval token issued for one operation/device is replayed
for a different operation or device, or reused after expiry.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — tokens are visible in audit logs and could be captured |
| Impact | **High** — cross-device or cross-operation privilege escalation |
| Mitigation | 1. Tokens are **single-use**: consumed on first successful application. 2. Tokens embed `operation` + `device_serial` + `issued_at` + `expires_at`; the safety engine validates all four before allowing execution. 3. Expired tokens are rejected with `approval_expired` (not `approval_required`). 4. No cross-device propagation: a token for `emulator-5554` is invalid for `emulator-5556`. 5. Token generation uses a cryptographically random 256-bit value; not predictable. |
| Residual risk | **Low** — single-use + 4-field validation + 300 s expiry bounds replay window to 5 minutes and a single op/device pair. |

---

### T-05: Physical device exposure via ADB

**STRIDE:** Tampering / Information Disclosure
**Description:** If physical devices are opted into the allowlist, ADB shell
access grants **root-equivalent** control on the device (for ADB-connected
debug builds) or **shell** user access. An AI agent could install arbitrary
APKs, read logs, exfiltrate data, or factory-reset the phone.

| Attribute | Value |
|---|---|
| Likelihood | **Low** (default policy: physical devices disabled) / **Medium** (after opt-in) |
| Impact | **Critical** — user's personal device; data loss, privacy breach, or bricked device |
| Mitigation | 1. **Default policy: physical devices are not in the allowlist.** The safety engine rejects any request targeting a serial that does not start with `emulator-` with `device_not_authorized`. 2. Physical device opt-in is a **two-step** process: (a) user edits config to add serials, (b) explicit confirmation in the Tauri UI that the user has read the physical-device risk notice. 3. All ADB operations go through the `droidfoundry-adb` crate, which only exposes **typed, catalogued operations** — no raw shell string. 4. Sensitive operations (`app.install`, `app.uninstall`, `emulator.wipe_data`, physical `device.reboot`) require approval tokens even when the device is allowlisted. 5. ADB connection state (USB/Wi-Fi) is surfaced in the Tauri UI so the user knows which devices are reachable. |
| Residual risk | **Medium** — after opt-in, the user has explicitly accepted the risk; the safety engine still enforces approval on destructive ops. |

---

### T-06: Untrusted APK installation via `app.install`

**STRIDE:** Tampering
**Description:** An AI agent (or malicious Maestro flow) installs a crafted
APK on an emulator. The APK may contain a malicious service, exploit an
emulator vulnerability, or (on a physical device) compromise the user's phone.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — LLM agents can be directed to install APKs; malicious APKs are a known vector in Android dev |
| Impact | **High** (physical device) / **Medium** (emulator — blast radius limited) |
| Mitigation | 1. `app.install` is classified as **destructive** (requires approval token) in the default policy. 2. APK path validation: the Core resolves the `apkPath` parameter to an absolute path and rejects paths outside the user's workspace directory (configurable allowlist) — prevents path traversal to system binaries. 3. APK integrity: the Core computes SHA-256 before install and stores it in the job record; no code signing verification in v1 (documented as a known gap). 4. Emulator-only default policy means the primary target is disposable; physical device install additionally requires physical-device opt-in. 5. `app.uninstall` is also destructive; install/uninstall pairs are logged as a single job. |
| Residual risk | **Medium** — SHA-256 integrity check does not verify the APK is *safe*, only that it is what was expected. Code signing verification is a Phase 2 item. |

---

### T-07: Path traversal in `artifact.export`

**STRIDE:** Tampering
**Description:** `artifact.export` accepts a `destPath` parameter. A malicious
client could set `destPath` to `../../../../etc/cron.d/malicious` or
`C:\\Windows\\System32\\evil.dll` to write files outside the artifact store.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — parameter is a free-form path string |
| Impact | **High** — arbitrary file write on the host |
| Mitigation | 1. The Core canonicalizes `destPath` using `fs::canonicalize` and verifies the result is within the configured artifact output directory (default: `~/.droidfoundry/artifacts/`). 2. If `destPath` is omitted, the Core writes to the managed artifact store and returns an `artifactId` — the client then calls `artifact.get` to read metadata, never a raw path. 3. Symlinks in `destPath` are resolved before the boundary check. 4. The artifact store directory is created with `0700` permissions (Unix) / owner-only ACL (Windows). |
| Residual risk | **Low** — canonicalization + directory boundary check prevents traversal. |

---

### T-08: Local viewer (scrcpy) loopback exposure

**STRIDE:** Information Disclosure
**Description:** The Live Viewer launches scrcpy, which opens a local TCP
server (default `127.0.0.1:5557`) to stream video. Any local process on the
same host can connect to that port and view the device screen.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — port is always open while scrcpy runs |
| Impact | **Low** — screen content is visible; scrcpy does not expose input injection over the TCP stream (input is injected via ADB separately) |
| Mitigation | 1. scrcpy is launched with `--no-control` when recording only (viewer mode is separate). 2. The port is bound to `127.0.0.1` (loopback only) — no external network exposure. 3. The process supervisor tracks the scrcpy process tree and kills it on session end; the port is not held open after the viewer closes. 4. Document in the UI that scrcpy runs as the same user and any local process can read the stream (known limitation). |
| Residual risk | **Low** — loopback-only + same-user trust model. |

---

### T-09: Dependency supply chain

**STRIDE:** Tampering
**Description:** A compromised or malicious dependency (Rust crate, npm package,
or external tool binary) executes arbitrary code in the Core process or
installs a backdoored `adb` / `maestro` binary.

| Attribute | Value |
|---|---|
| Likelihood | **Low–Medium** — Rust ecosystem has good audit tooling; npm ecosystem has larger attack surface |
| Impact | **Critical** — Core compromise = all device operations available to attacker |
| Mitigation | 1. **All Rust dependencies: MIT or Apache-2.0 only** (decision D-20). 2. `cargo-audit` + `cargo-deny` in CI: license check, vulnerability DB check, banned crates. 3. **npm dependencies:** `pnpm audit` in CI; lockfile enforced (`--frozen-lockfile` in CI). 4. **External tool binaries:** `adb` comes from the Android SDK (Google-signed); `maestro` and `scrcpy` are pinned to specific versions and checksummed on download. 5. `droidfoundry-process` runs external tools with structured args (`Vec<String>`); no shell interpolation — a compromised tool binary cannot escalate through shell injection. 6. CI runs `cargo tree` diff on every merge to flag new dependencies for review. |
| Residual risk | **Medium** — transitive dependencies of `maestro` (Java runtime) are outside cargo audit's reach; documented as a manual review requirement. |

---

### T-10: Secrets in config files and environment

**STRIDE:** Information Disclosure
**Description:** The `droidfoundry-config` crate may store credentials
(GitHub PAT for CI, ADB keys, API keys for optional cloud integrations).
A local file read (via `artifact.export` traversal, or by any same-user
process) could exfiltrate these.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — config files are in the user's home directory, readable by all same-user processes |
| Impact | **High** — credential compromise |
| Mitigation | 1. Config file (YAML/JSON) stored in `~/.droidfoundry/config.toml` with `0600` permissions (Unix) / owner-only ACL (Windows). 2. No secrets are logged by the Core or MCP server. 3. The MCP server does not read the config file directly — it receives pre-resolved values from the Core. 4. Optional: `droidfoundry-config` supports reading secrets from the OS keychain (Windows Credential Manager / macOS Keychain / libsecret on Linux) — Phase 2 item. 5. The Tauri app settings UI masks secret fields; values are never sent over IPC. |
| Residual risk | **Medium** — same-user processes can still read the config file; OS keychain integration (Phase 2) reduces this. |

---

### T-11: Telemetry data exfiltration (Maestro / mobile-mcp)

**STRIDE:** Information Disclosure
**Description:** External tools (`maestro`, `mobile-mcp`) may send telemetry
(device serials, test results, crash reports) to vendor endpoints. In a
corporate or privacy-sensitive environment, this leaks test data.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — `mobile-mcp` telemetry must be explicitly disabled (see `UPSTREAM_AUDIT.md` § 4) |
| Impact | **Medium** — test data and device serials sent to third parties |
| Mitigation | 1. `mobile-mcp` (if adopted): set `MOBILE_MCP_TELEMETRY_DISABLED=1` **and** verify in source that the env var gates all telemetry paths — do not rely on the env var alone (documented in `UPSTREAM_AUDIT.md` § 4). 2. `maestro`: no telemetry in the CLI by default; verify in the release notes. 3. The Core does **not** collect or transmit any telemetry in v1. Telemetry is an optional, explicitly-enabled, user-visible feature (Phase 2+). 4. Outbound network calls from external tools are not intercepted by the Core in v1 — documented as a known limitation. |
| Residual risk | **Low** — Core has no telemetry; external tool telemetry is gated by env vars and documented. |

---

### T-12: Malicious Maestro flow file

**STRIDE:** Tampering
**Description:** A crafted Maestro YAML flow (`maestro.run_flow`) could
contain arbitrary shell commands in step definitions (Maestro supports
`launch` and `shell` step types). A malicious flow file in the workspace
could execute arbitrary commands on the host.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — flow files are user-authored; a malicious or corrupted flow is a realistic vector |
| Impact | **High** — arbitrary command execution as the Core user |
| Mitigation | 1. `maestro.validate_flow` runs before execution; the validator (Maestro's own linter) catches syntactically invalid flows but does not flag malicious `shell` steps — this is a known gap. 2. **Policy decision:** the Core runs Maestro with `--device <serial>` only on **emulator serials** by default. Physical device flows require physical-device opt-in. 3. Flow file path validation: `flowPath` is canonicalized and checked against the user's workspace allowlist (same mechanism as T-06 / T-07). 4. Flow execution runs in a **job** context; the job's process tree is tracked and can be cancelled. 5. Document that `shell` steps in Maestro flows are **not** validated by the safety engine in v1 — this is a known limitation. Recommended workflow: review flow files before running, especially from untrusted sources. 6. Phase 2: add a `shell_step_restriction` config flag that forbids `shell` type steps in flows (Maestro flag to be verified). |
| Residual risk | **Medium** — `shell` steps in flows bypass the safety engine; path validation limits file access but not command content. |

---

### T-13: ADB trust boundary — USB / Wi-Fi device authorization

**STRIDE:** Spoofing
**Description:** A physical Android device connected via USB requires
authorization on the device side (USB debugging dialog). If the user
permanently authorizes the host, any subsequent host process can run ADB
shell commands. An attacker who gains code execution on the host can
exploit the authorized ADB session to interact with the phone.

| Attribute | Value |
|---|---|
| Likelihood | **Low** — requires host compromise first |
| Impact | **Critical** — phone fully accessible |
| Mitigation | 1. Default policy excludes physical devices (T-05). 2. ADB keys are stored in `~/.android/adbkey` — protect with `0600`. 3. The Core does **not** auto-accept new device authorizations; the user must manually confirm on the phone. 4. Wi-Fi ADB (`adb tcpip`) is not used by default; only USB or emulator gRPC. 5. Document that revoking ADB authorization on the phone (Settings → USB debugging → Revoke) is the recovery mechanism for a compromised host. |
| Residual risk | **Low** (emulator-only default) / **Medium** (after physical opt-in + host compromise). |

---

### T-14: Concurrent access to ADB server

**STRIDE:** Tampering
**Description:** ADB uses a single server process (`adb server`) per host.
Multiple Core instances (or the user's own `adb` CLI) share it. A conflicting
`adb kill-server` from another tool could interrupt in-flight DroidFoundry
operations.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — common in dev environments with multiple tools |
| Impact | **Medium** — in-flight operations fail; no data corruption (ADB is stateless per command) |
| Mitigation | 1. The Core uses `adb -P <port>` with a **dedicated ADB server port** (configurable, default `5037` unless already in use) to isolate from user's CLI. 2. Job operations are idempotent where possible; a `device_not_ready` error prompts the client to retry. 3. The process supervisor detects ADB server loss and surfaces `tool_unavailable` rather than silently retrying indefinitely. 4. Document that the user should not run `adb kill-server` while a DroidFoundry job is in flight. |
| Residual risk | **Low** — dedicated port reduces contention; remaining risk is user error. |

---

### T-15: Tauri frontend (WebView) XSS / injected JS

**STRIDE:** Tampering
**Description:** The Tauri desktop app renders UI in a WebView (WebView2 on
Windows, WKWebView on macOS, WebKitGTK on Linux). If a remote resource is
loaded in the WebView (e.g. a report rendered from a Maestro HTML report
artifact), a XSS payload in that content could access Tauri's IPC bridge and
invoke arbitrary Rust commands.

| Attribute | Value |
|---|---|
| Likelihood | **Low** — Tauri 2.x disables remote content by default (`remoteUrl` is not set); all content is local |
| Impact | **High** — if WebView2's `WebMessage` bridge is reachable from injected JS, an attacker could invoke any Tauri command |
| Mitigation | 1. Tauri 2.x CSP: the desktop app sets a strict `Content-Security-Policy` that allows only `self` and the local artifact store directory. 2. Tauri command whitelist: only explicitly declared `#[tauri::command]` functions are callable; there is no generic "execute arbitrary Rust" command. 3. `droidfoundry-core` is linked in-process; the Tauri command layer is a thin validated wrapper — no string-based command dispatch. 4. Maestro HTML reports are rendered in a **sandboxed iframe** with `sandbox="allow-scripts"` (no `allow-same-origin`) if displayed in the UI. 5. WebView2 / WKWebView auto-updates are tracked as a supply-chain item (T-09). |
| Residual risk | **Low** — Tauri 2's default lockdown + command whitelist + CSP prevent the primary vectors. |

---

### T-16: Job cancellation leaving orphaned processes

**STRIDE:** Denial of Service
**Description:** `job.cancel` kills the root process, but if the process tree
is not fully killed (e.g. a child process forks before the kill signal),
orphaned `maestro`, `scrcpy`, or `adb` processes can persist, consuming CPU,
holding file locks, or maintaining device connections.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — process trees on Windows require `TerminateProcess` on all children |
| Impact | **Low** — resource leak; device may remain in an inconsistent state |
| Mitigation | 1. `droidfoundry-process` tracks the full process tree (Windows: job object with `JOB_OBJECT_KILL_ON_JOB_CLOSE`; Unix: `process_group` + `kill(-pid)`). 2. `job.cancel` sends SIGTERM (Unix) / `TerminateProcess` (Windows) to the **entire tree**, then waits 5 s, then SIGKILL. 3. After cancellation, the Core verifies the process tree is fully reaped; orphaned PIDs are logged. 4. The ADB server is **not** killed by `job.cancel` — only the specific tool process. |
| Residual risk | **Low** — OS-level process tree kill covers the primary case; rare fork-after-kill edge cases logged. |

---

### T-17: Emulator data partition exposure

**STRIDE:** Information Disclosure
**Description:** AVD data partitions (`-data` / `userdata.img`) contain
installed apps, their data, and system logs. If an emulator was used to test
an app that connected to real user accounts, the data partition contains
session tokens. The artifact store or a diagnostic bundle could include this.

| Attribute | Value |
|---|---|
| Likelihood | **Medium** — any test session with real credentials in an emulator is at risk |
| Impact | **Medium** — credential / session-token leakage into diagnostic bundles |
| Mitigation | 1. `diagnostics.collect` with `includeLogcat: true` captures logcat, which may contain tokens printed to stdout by apps under test. 2. The diagnostics bundle is stored locally in the artifact store (not uploaded); the user is responsible for redacting before sharing. 3. `emulator.wipe_data` is available as a destructive operation (approval-gated) to clear the partition after testing. 4. Document in the diagnostics report: "This bundle may contain sensitive data from the device's logcat. Redact before sharing." 5. Phase 2: add a logcat scrubber that masks common token patterns (Bearer, API keys) in diagnostic bundles. |
| Residual risk | **Medium** — logcat scrubbing is not implemented in v1; user must redact manually. |

---

## 2. Threat Summary Matrix

| ID | Threat | Likelihood | Impact | Residual Risk | Primary Mitigation |
|---|---|---|---|---|---|
| T-01 | Named pipe impersonation (Win) | Medium | High | Low | DACL + approval tokens |
| T-02 | UFS symlink / bind race (Unix) | Low | High | Low | 0600 + probe-before-rebind |
| T-03 | Destructive request without approval | Medium | High | Low | Fail-closed safety engine + approval tokens |
| T-04 | Approval token replay | Medium | High | Low | Single-use, 4-field validation, 300 s expiry |
| T-05 | Physical device ADB exposure | Low/Med | Critical | Medium | Default: physical devices disabled; opt-in + risk notice |
| T-06 | Malicious APK install | Medium | High | Medium | Path validation + SHA-256 + approval gate |
| T-07 | Path traversal in artifact.export | Medium | High | Low | Canonicalize + directory boundary check |
| T-08 | scrcpy loopback exposure | Medium | Low | Low | 127.0.0.1 bind + process tree kill |
| T-09 | Dependency supply chain | Low–Med | Critical | Medium | cargo-audit + pnpm audit + version pinning |
| T-10 | Secrets in config | Medium | High | Medium | 0600 perms + no secrets in logs + keychain (Ph2) |
| T-11 | Telemetry exfiltration | Medium | Medium | Low | Env var gating + no Core telemetry in v1 |
| T-12 | Malicious Maestro flow | Medium | High | Medium | Path validation + emulator-only default + review workflow |
| T-13 | ADB USB/Wi-Fi authorization | Low | Critical | Low | Manual device-side authorization + default emulator-only |
| T-14 | ADB server contention | Medium | Medium | Low | Dedicated ADB port + idempotent retries |
| T-15 | Tauri WebView XSS | Low | High | Low | CSP + command whitelist + sandboxed iframe |
| T-16 | Orphaned processes after cancel | Medium | Low | Low | OS process tree kill + 5 s grace |
| T-17 | Emulator data partition leakage | Medium | Medium | Medium | Local-only bundles + wipe_data + logcat scrubber (Ph2) |

---

## 3. Threat Model Review Cadence

- **Phase 2 (MCP live):** Reassess T-03, T-04 (approval flow in production), T-12 (first real Maestro flows).
- **Phase 4 (physical device opt-in):** Reassess T-05, T-13, T-17 with physical-device-specific scenarios.
- **Quarterly:** `cargo audit` + `pnpm audit` in CI (T-09).
- **On external tool version bump:** Verify checksums and changelogs for `maestro`, `scrcpy`, `adb` (T-09, T-11, T-14).

---

## 4. Related Documents

| Document | Relationship |
|---|---|
| `docs/architecture/IPC_PROTOCOL.md` | Wire protocol details referenced in T-01, T-02 |
| `docs/architecture/COMPONENT_BOUNDARIES.md` | Boundary 4 (safety engine) is the enforcement point for T-03, T-04 |
| `docs/architecture/SYSTEM_OVERVIEW.md` | Trust boundary diagram in § 0.2 |
| `docs/security/PERMISSION_MODEL.md` | Operation classification and approval state machine |
| `docs/architecture/UPSTREAM_AUDIT.md` | Tool-specific risks: Maestro (T-12), mobile-mcp (T-11), scrcpy (T-08) |
