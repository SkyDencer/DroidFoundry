# DroidFoundry — Milestones

**Last updated:** 2026-12-24

---

## M0 — Foundation (Phases 0–1) ✅

**Exit criteria:**
- [x] Repository initialized with remote
- [x] Environment audited and documented
- [x] Rust toolchain installed and verified (cargo build works)
- [x] Architecture documentation complete (9 core docs)
- [x] Risk register established
- [x] Upstream tool audit complete

**Verification:**
```bash
# Confirm Rust toolchain
rustc --version   # 1.100.1
cargo build       # success in probe crate
```

**Exit date:** 2026-12-24

---

## M1 — Rust Core & Domain (Phases 3–4)

**Exit criteria:**
- [ ] All 12 Rust crates scaffolded and `cargo build` passes
- [ ] Domain models (Device, Emulator, Job, Artifact, Session) implemented
- [ ] Job state machine with transition validation + tests
- [ ] Safety engine with operation classification + tests
- [ ] Event type definitions + tests
- [ ] Configuration crate with schema migration + tests
- [ ] `cargo test` — all unit tests pass

**Gate B check:**
- [ ] Rust builds cleanly
- [ ] Unit tests pass
- [ ] State machine verified
- [ ] Safety policy tested

---

## M2 — ADB & Device Management (Phase 5)

**Exit criteria:**
- [ ] SDK environment discovery (SDK path, ADB location, versions)
- [ ] Device discovery via ADB (list, state, info)
- [ ] Process management (spawn, timeout, cancel) with tests
- [ ] Integration test: real ADB on host discovers connected emulator/device

**Gate C check:**
- [ ] ADB detected
- [ ] Device identity verified
- [ ] Lifecycle tested

---

## M3 — Emulator Management (Phase 6)

**Exit criteria:**
- [ ] AVD discovery
- [ ] Emulator start + boot readiness
- [ ] Emulator stop / restart
- [ ] AVD creation
- [ ] Destructive op approval (wipe, delete)
- [ ] Integration test: full emulator lifecycle on host

---

## M4 — Application Management (Phase 7)

**Exit criteria:**
- [ ] APK installation
- [ ] Package discovery / launch / terminate
- [ ] Controlled uninstall + data clearing (approval-gated)

---

## M5 — Automation Provider System (Phase 8)

**Exit criteria:**
- [ ] Provider interface implemented
- [ ] ADB uiautomator provider (primary)
- [ ] Semantic element observation + action
- [ ] Coordinate fallback
- [ ] Action verification (post-action screenshot diff or state check)

**Gate D check:**
- [ ] Provider works
- [ ] UI observations structured
- [ ] Actions verified
- [ ] Failures reported

---

## M6 — Maestro Integration (Phase 9)

**Exit criteria:**
- [ ] Maestro CLI detection + version check
- [ ] Flow discovery + validation
- [ ] Flow execution as job
- [ ] Report + screenshot collection
- [ ] Example YAML flows (8 scenarios)
- [ ] Real test execution on Windows host

---

## M7 — MCP Server (Phase 11)

**Exit criteria:**
- [ ] MCP server scaffold (TypeScript)
- [ ] All tool categories implemented per CORE_API.md
- [ ] Rust Core IPC client working
- [ ] Zod input validation
- [ ] Structured error mapping
- [ ] Real MCP client integration test

**Gate E check:**
- [ ] Real MCP client connects
- [ ] Tools expose implemented functionality
- [ ] Invalid arguments rejected
- [ ] Safety policy applies

---

## M8 — Tauri Desktop Application (Phase 12)

**Exit criteria:**
- [ ] Dashboard with real backend data
- [ ] Device / Emulator / Job / Logs / Artifacts / Settings screens
- [ ] No mock data in production code
- [ ] Keyboard accessible

**Gate F check:**
- [ ] UI uses real backend state
- [ ] Main workflows work
- [ ] No critical UI crashes

---

## M9 — CLI (Phase 13)

**Exit criteria:**
- [ ] All CLI commands from spec implemented
- [ ] Structured JSON output mode
- [ ] Human-readable default output

---

## M10 — Integration & Reliability (Phase 14)

**Exit criteria:**
- [ ] Full E2E scenario (16 steps from spec §20.5)
- [ ] Security tests (12 cases from spec §20.6)
- [ ] Failure injection tests
- [ ] Cancellation tests
- [ ] Multiple-emulator evaluation

---

## M11 — Packaging (Phase 15)

**Exit criteria:**
- [ ] Windows installer built
- [ ] Clean install test
- [ ] Upgrade test
- [ ] Uninstall test
- [ ] Configuration preservation test
- [ ] SBOM generated

**Gate G check:**
- [ ] Clean Windows build
- [ ] Installer tested
- [ ] Documentation accurate

---

## M12 — Release Preparation (Phase 16)

**Exit criteria:**
- [ ] All documentation complete and accurate
- [ ] Release checklist complete
- [ ] Known limitations documented
- [ ] Engineering report delivered
- [ ] Repository ready for public release
