# DroidFoundry — Roadmap

**Last updated:** 2026-12-24

---

## Release 0.1 — Core + MCP (Target: M5 milestone)

- Rust Core with device registry, job scheduler, safety engine
- ADB integration: device discovery, APK install/launch
- Emulator lifecycle: start/stop/restart with boot readiness
- ADB uiautomator automation provider (semantic UI)
- Maestro E2E test engine integration
- MCP server with all tool categories from CORE_API.md
- Basic CLI (`doctor`, `devices`, `emulators`, `maestro run`)
- SQLite job history
- Unit + integration test suite

## Release 0.2 — Desktop App (Target: M8 milestone)

- Tauri desktop application:
  - Dashboard (environment status, ADB state, active emulators)
  - Device manager
  - Emulator manager
  - Job center
  - Logs viewer
  - Artifacts browser
  - MCP status + settings
- scrcpy live viewer integration
- Logcat reader (bounded, filterable)
- Diagnostic bundle collection

## Release 0.3 — Reliability + Packaging (Target: M10–M11)

- Full E2E test suite (16-step scenario)
- Security test suite (12 cases)
- Failure injection tests
- Windows installer (MSI via Tauri bundler)
- SBOM generation
- Dependency audit (license + security)
- Upgrade + uninstall test procedures

## Release 1.0 — Public Release (Target: M12)

- All documentation complete and accurate
- Known limitations documented
- CI green on all supported Windows configurations
- Release notes + changelog
- Repository published as open-source (Apache-2.0)

---

## Deferred / Future

- Multi-emulator concurrent reliability (architecturally ready; not yet tested)
- macOS / Linux platform adapters (spec permits; not in scope for 0.x)
- Playwright integration for PWA testing
- Android Agent MCP as first-class semantic provider
- Mobile MCP as optional provider (telemetry verification required)
- Physical device support (explicit opt-in; not in 0.x)
- Remote/headless deployment modes
- Plugin system for custom automation providers
