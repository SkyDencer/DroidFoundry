# DroidFoundry — Initial Risk Register

**Date:** 2026-12-24

| ID | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R-01 | Rust toolchain missing — cannot build core | **High** | **Blocking** | Install via rustup before Phase 3; verify `cargo build` succeeds |
| R-02 | scrcpy not installed — Live Viewer feature blocked | Medium | Medium | Download pre-built Windows binary; add to tool detection; feature-gate |
| R-03 | Maestro CLI not installed — E2E test engine unavailable | Medium | Medium | `maestro install` or manual download; verify Java 17 compatibility on Windows |
| R-04 | i5-6500T has limited sustained CPU; may bottleneck emulator + Rust build | Medium | Medium | Limit to single emulator; document minimum hardware requirements; use release profile optimization |
| R-05 | Intel HD 530 lacks H2O+ GPU acceleration; emulator may use SW renderer | High | Low | Detect renderer in emulator config; document; not a blocker |
| R-06 | C: drive only ~26 GB free; large builds may overflow | Low | Medium | Use G: for cargo target dir; `.cargo/config.toml` target-dir override |
| R-07 | No AVDs exist — E2E scenarios require creating an AVD | Low | Low | Use `avdmanager create` in Phase 6; documented in testing setup |
| R-08 | ANDROID_HOME not set — SDK discovery must be path-based | Low | Low | DroidFoundry environment discovery handles this |
| R-09 | GitHub PAT / GitLab token status — repo push may require token refresh | Low | Low | Verify credentials before Phase 3 push; use stored token |
| R-10 | Tauri + Rust + Node multi-toolchain CI complexity | Low | Low | Phase 3 defines toolchain pinning; CI uses pinned versions |
