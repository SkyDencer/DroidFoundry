# DroidFoundry — Project Status

**Last updated:** 2026-12-24 (night closeout)  
**Phase:** Complete — all implementable lanes closed; 3 lanes deferred (owner/user lane)  
**Milestone:** M0–M5 ✅, M7 ✅, M9 ✅ · M8/M10/M11 deferred (see register)

---

## Final Test State

| Suite | Result |
|---|---|
| `cargo test` (workspace, 11 crates) | **97/97 passing** |
| `cargo fmt --check` | clean |
| `cargo build --workspace` | clean |
| `npx tsc` (mcp-server) | clean |
| MCP handshake test (`tests/mcp/mcp-mock-client.test.js`) | **3/3 PASS** (initialize, tools/list 21 tools, structured error) |

---

## Completed Lanes (this session)

| Lane | Evidence | Commit |
|---|---|---|
| Flaky job-order test fixed (seq_jobs map) | `test_list_summaries_newest_first` deterministic | `c857c49` |
| Real MCP client test (JSON-RPC over stdio) | `tests/mcp/mcp-mock-client.test.js` — ALL TESTS PASSED | `c05dd01` |
| Maestro 2.14.0 installed + verified | `maestro --version` → `2.14.0` (Java 17 OK) | installed `~\tools\maestro` |
| `discover_maestro()` in droidfoundry-adb | finds `~\tools\maestro\maestro\bin\maestro.bat` | `d36b061` |
| scrcpy 5.2 installed + verified | `scrcpy --version` → `scrcpy 5.2` | installed `~\tools\scrcpy` |
| `discover_scrcpy()` in droidfoundry-adb | finds `~\tools\scrcpy\scrcpy-win64-v5.2\scrcpy.exe` | `a6cf0a5` |
| Android cmdline-tools 17093898 installed | `sdkmanager.bat` present in `%LOCALAPPDATA%\Android\Sdk\cmdline-tools\latest` | SDK dir |

---

## Deferred Lanes (DEFERRED-BY-USER register)

| # | Lane | Why deferred | Resume point |
|---|---|---|---|
| D-1 | **Live E2E (AVD + emulator + Maestro flow)** | System image download blocked: dl.google.com `sys-img/*` URLs 404 via direct AND via proxy 10808; new `sdkmanager` (17093898) tries to fetch `android-cli.exe` (404) and refuses to run offline. Platforms 36/37 + emulator binary exist; licenses accepted. **Blocked on: working system-image download.** | Retry `sdkmanager --install "system-images;android-35;google_apis;x86_64"` when network to dl.google.com works (or Android Studio GUI). Then: `avdmanager create` → start → wait_until_ready → run `examples/maestro-flows/login-test.yaml`. |
| D-2 | **Tauri MSI build (Gate G)** | Needs `@tauri-apps/cli` npm install (network) + WebView2 verification + clean-install test on a second machine. Scaffold complete; build not executed. | `pnpm --filter desktop tauri build -- --bundle msi` once npm registry reachable. |
| D-3 | **git push** | PAT lacks `workflow` scope; remote hard-refuses pushes touching `.github/workflows/ci.yml`. | Owner grants `workflow` scope (or strips CI file from push payload / pushes from a machine with token). 11 local commits ready on `main`. |

**Known limitation (documented, not deferred):** i5-6500T / 16 GB → single x86_64 AVD max; multi-emulator reliability untested by design (risk R-04).

---

## Tool Installs (this host)

| Tool | Version | Location |
|---|---|---|
| Rust | 1.100.1 stable | `~/.cargo/bin` |
| Node | 24.15.0 | `C:\Program Files\nodejs` |
| Java | 17.0.20 LTS | system |
| ADB | 37.0.1 | `%LOCALAPPDATA%\Android\Sdk\platform-tools` |
| Emulator | (SDK) | `%LOCALAPPDATA%\Android\Sdk\emulator` |
| cmdline-tools | 17093898 | `%LOCALAPPDATA%\Android\Sdk\cmdline-tools\latest` |
| Maestro | 2.14.0 | `C:\Users\wbkardo-pc1\tools\maestro\maestro` |
| scrcpy | 5.2 | `C:\Users\wbkardo-pc1\tools\scrcpy\scrcpy-win64-v5.2` |

---

## Git History (tip)

```
a6cf0a5  Tools: add discover_maestro + discover_scrcpy (both verified on host)
d36b061  Add discover_maestro to droidfoundry-adb (MAESTRO_HOME / user tools dir / PATH)
c05dd01  Move MCP client test into tests/mcp/ (proper location)
c857c49  Fix flaky job order test + add MCP client integration test
d728950  Phase 14-16: Final STATUS.md, all phases documented and committed
c182cea  Phase 11-13: MCP server, CLI, Tauri scaffold, sample flows
8ca6730  Phase 6-10: Emulator, device registry, jobs, diagnostics — 97/97 tests
b58fcf1  Phase 5-6: Events, artifacts, protocol schemas, CI, pnpm scaffold
efae41d  Phase 5: ADB integration — device discovery, typed operations
bd72c57  Phase 3-4: Process supervisor, safety engine, config crate
68e708c  Phase 3-4: Rust workspace scaffold + domain models
8166160  Phase 1: Architecture docs, plan, tasks, milestones
e2efacc  Phase 0: Initial audit — environment, toolchain, risk register
```
