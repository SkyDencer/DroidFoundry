# DroidFoundry — Upstream Technology Audit

**Date:** 2026-12-24  
**Scope:** Required upstream projects + additional tool candidates

---

## 1. Droid-Lab-MCP (cirkasssian/Droid-Lab-MCP)

| Item | Finding |
|---|---|
| License | To verify — check repo |
| Platform | Windows-primary |
| Role | Reference for MCP ADB tool design |
| Reuse decision | **Reference only** — study tool naming and schema; do not fork |
| Key notes | Raw shell ADB execution is exposed; DroidFoundry must NOT do this. Study its tool list for gaps to avoid. |

**Actions:**
- [ ] Fetch README and tool list from GitHub
- [ ] Review security boundary model
- [ ] Note tool naming conventions for compatibility

---

## 2. Maestro (mobile-dev-inc/maestro)

| Item | Finding |
|---|---|
| License | Apache-2.0 |
| Platform | Cross-platform (Windows supported) |
| Runtime | Requires Java 11+; JDK 17 confirmed on host |
| Role | **Primary deterministic E2E test engine** |
| Reuse decision | **Adopt** — integrate as external CLI; do not reimplement |

**Key integration points:**
- CLI: `maestro test <flow.yaml>`
- Output: JSON test report + screenshots
- Device selection: `--device <serial>`
- Failure artifacts: screenshots at each step, video (optional)
- Java 17 compatibility: confirmed working

**Actions:**
- [ ] Install Maestro CLI (verify Windows binary availability)
- [ ] Create example YAML flows
- [ ] Test actual flow execution on host

---

## 3. Android Agent MCP (baiamansama/android-agent-mcp)

| Item | Finding |
|---|---|
| License | To verify |
| Platform | On-device agent (APK installed on target) |
| Role | Semantic UI automation via Accessibility API |
| Reuse decision | **Evaluate** — potential provider for semantic element interaction |

**Performance note (from spec):**
- Upstream claims 12–56 ms device-side retrieval
- This is **not** end-to-end MCP latency
- Must benchmark separately: device retrieval, ADB transport, host processing, MCP round-trip

**Actions:**
- [ ] Review architecture (APK + accessibility service)
- [ ] Check maintenance status
- [ ] Benchmark on host emulator if adopted

---

## 4. Mobile MCP (mobile-next/mobile-mcp)

| Item | Finding |
|---|---|
| License | To verify |
| Platform | Node.js + ADB |
| Role | Screenshot, UI element discovery, gestures, recording |
| Reuse decision | **Conditional** — adopt if it adds capabilities not covered by Maestro + ADB fallback |

**Critical:**
- Telemetry: must verify it is **off by default**; test with `MOBILE_MCP_TELEMETRY_DISABLED=1`
- Do not trust env var alone — verify in code

**Actions:**
- [ ] Review telemetry implementation
- [ ] Test Windows emulator compatibility
- [ ] Document telemetry disablement procedure

---

## 5. Additional Candidates

| Tool | Role | Decision |
|---|---|---|
| `android-emulator` (binary in SDK) | Emulator process management | **Adopt** — shell out to `emulator` binary |
| `scrcpy` | Live screen viewer / recording | **Adopt** — external binary; feature-gate if not installed |
| `uiautomator` (ADB shell) | Native UI hierarchy XML dump | **Adopt** — ADB shell command; ADB fallback provider |
| `adb` (platform-tools) | All device operations | **Adopt** — already in SDK |
| `WebView2` | Tauri desktop runtime | **Adopt** — standard on Win11 |
| `tokio` | Rust async runtime | **Adopt** — standard |
| `serde` + `serde_json` | Serialization | **Adopt** — standard |
| `tracing` | Structured logging | **Adopt** — standard |
| `thiserror` | Typed errors at boundaries | **Adopt** — standard |
| `Tauri 2.x` | Desktop shell | **Adopt** — current stable |
| `React 18+` | UI framework | **Adopt** |
| `Zod` | Runtime schema validation (MCP) | **Adopt** |
| `@modelcontextprotocol/sdk` | MCP protocol | **Adopt** — official SDK |

---

## 6. Technology Decision Summary

| Area | Decision | Rationale |
|---|---|---|
| E2E test engine | Maestro (external CLI) | Mature, deterministic, YAML flows, JSON reports |
| UI hierarchy | ADB `uiautomator dump` (primary) | No APK install required; accessible on all devices |
| Live viewer | scrcpy (external binary) | Mature, low-latency; do not reinvent |
| MCP SDK | `@modelcontextprotocol/sdk` | Official, maintained, spec-compliant |
| Rust async | tokio | Standard, widely used |
| Error model | thiserror (typed) + anyhow (internal) | Clear public boundaries |
| Desktop | Tauri 2 + React 18 | Lightweight, native feel, typed commands |
| Validation | Zod (TS) + serde (Rust) | Runtime + compile-time |
| Logging | tracing | Structured, filterable |
