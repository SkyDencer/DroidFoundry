# DroidFoundry — Project Status

**Last updated:** 2026-12-26 (live re-run verification)  
**Phase:** Complete — D-1 (live E2E) ✅, D-2 (Tauri MSI) ✅, D-3 (git push) ✅ — all three lanes closed  
**Milestone:** M0–M5 ✅, M7 ✅, M9 ✅, M10 (integration/reliability) ✅, D-1/D-2/D-3 ✅ — project complete

> **Live re-verification 2026-12-26:** Full test suite re-run on a fresh boot — `droidfoundry-cli devices list` / `emulators list` / `apps launch com.android.settings` all green against `emulator-5554`; Maestro `df-smoke.yaml` **6/6 COMPLETED, exit 0** (launch → assert "Settings" → tap "Network & internet" → assert "Internet" → tap "Internet" → assert "T-Mobile"). Root-caused & fixed a recurring ANR: the host (i5-6500T, 16 GB) was swapping when the AVD's default 8 GB heap over-committed, so `systemui` kept ANR'ing and Settings never rendered. Fix: `hw.ramSize=4096` + `hw.cpu.ncore=2` in `~\.android\avd\Pixel_9_API_35.avd\config.ini`, plus a cold boot (`-no-snapshot-load`). After the fix, no ANR on a clean boot and the whole flow is stable.

---

## Final Test State

| Suite | Result |
|---|---|
| `cargo test` (workspace, 11 crates + tests) | **111/111 passing** (was 99 at `c48de86`) |
| `cargo fmt --check` | clean |
| `cargo build --workspace` | clean |
| MCP handshake test (`tests/mcp/mcp-mock-client.test.js`) | 3/3 PASS |
| **Live E2E** (real emulator + Maestro) | ✅ 6/6 steps COMPLETED, exit 0 |

---

## D-1 Live E2E — CLOSED 2026-12-25

**Evidence chain (all actually executed):**

1. **Network unblock** — dl.google.com was reachable after all via the existing git proxy (127.0.0.1:10808); last night's 404s on `android-cli.exe` were transient.
2. **System image** — downloaded `x86_64-35_r09.zip` (1,738,815,903 bytes, sha256 `c67b9ba0ff5bc0eb6d046871bfa228af14d4d47b02f0cdae94f048e511b7566e`) from `dl.google.com/android/repository/sys-img/google_apis/`; extracted into `Sdk\system-images\android-35\google_apis\x86_64` (16 files incl. 3.5 GB `system.img`).
3. **AVD created** — `avdmanager create avd -n Pixel_9_API_35 -k "system-images;android-35;google_apis;x86_64"` → `Pixel_9_API_35` (pixel profile, Google APIs, Android 15).
4. **Emulator booted** — `emulator -avd Pixel_9_API_35 -no-window` → `emulator-5554` online, `sys.boot_completed=1`, props: Android 15 / `sdk_gphone64_x86_64` / x86_64. Boot screenshot captured (462,819 bytes).
5. **UI hierarchy** — `uiautomator dump` on the live device: 62 nodes, labels `T-Mobile`/`Wi-Fi`/`AndroidWifi` parsed correctly.
6. **Maestro flow** — `examples/maestro-flows/df-smoke.yaml`: launch Settings → assert "Settings" → tap "Network & internet" → assert "Internet" → tap "Internet" → assert "T-Mobile". **All 6 steps COMPLETED, exit 0.** First two runs failed legitimately (Android 15 Settings uses "Internet" not "Wi-Fi" as the row label) — caught by the screenshot-based debug artifacts, fixed, rerun green.
7. **CLI live verification** — `droidfoundry devices list/info`, `emulators list` (now returns `Pixel_9_API_35 [stopped]`), `apps list/launch`, `logs read` all executed against the live emulator.

**Real bugs found & fixed during E2E (regression-tested):**

| Bug | Root cause | Fix |
|---|---|---|
| `avdmanager` hung 30 s (timeout) when spawned from Rust | `.bat` blocks reading inherited stdin | `stdin(Stdio::null())` in `run_with_config` |
| avdmanager "not found" via direct spawn | Windows `.bat` needs an interpreter | `avdmanager_command()` → `cmd /c <bat> ...` |
| `list avd` returned 0 AVDs | cmdline-tools 24+ prints `Name:` instead of `Avd name:` | parser handles both generations + `Target:` field |
| CLI runtime panic "Cannot start a runtime from within a runtime" | `#[tokio::main]` + `block_on` per command | CLI is now sync `fn main()`; commands spawn their own runtime |
| `--verbose` rejected by new avdmanager | flag no longer valid for `list avd` | dropped the flag |

---

## Deferred (owner lane)

None — all three lanes (D-1, D-2, D-3) closed 2026-12-25.

> `droidfoundry emulators stop` verified: emulator shut down cleanly, no lingering `qemu-system-x86_64` process.

---

## D-2 Tauri Desktop MSI — CLOSED 2026-12-25

**Evidence (actually executed):**

| Artifact | Result |
|---|---|
| Frontend (`apps/desktop`) | React 18 + Vite dashboard — env / devices / emulators / jobs / MCP panels wired to real Tauri `invoke` commands; `tsc` + `vite build` clean (34 modules, 145.65 kB JS) |
| Tauri backend (`src-tauri`) | Standalone `[workspace]` (isolated from root cargo workspace), path deps fixed to `../../../crates/...`, `tauri.conf.json` v0.1.0 schema + semver `version`, npm build commands, `capabilities/default.json`, generated `icons/icon.ico` |
| **MSI build** | `npx tauri build --bundles msi` → `target/release/bundle/msi/droidfoundry-desktop_0.1.0_x64_en-US.msi` (**2.89 MiB**, sha256 `95c94f8ac766c189a4091ffa6622144176b97082d3a6339118ae176a2e404f40`) |
| Release exe | `target/release/droidfoundry-desktop.exe` (9.2 MB) |
| cargo check | clean (unused-imports fixed) |

**Bugs found & fixed during D-2:**
- `tauri.conf.json` had `"version": "2"` (schema version, not app semver) → WIX build failed "must be a semver string"; fixed to `0.1.0`
- `bundle.icon` was `[]` (empty) → "Couldn't find a .ico icon" at WIX step; generated a valid 32×32 `.ico` and referenced it
- Wrong path depth in `Cargo.toml` path deps (`../../../../` resolved to `G:\github_tools\crates`); fixed to `../../../`
- Desktop crate was accidentally in the root cargo workspace; added `[workspace]` to isolate it

**Remaining (owner lane):** clean-install test on a second machine — the MSI is produced and verified here, but first-run behavior on a clean Windows host can't be confirmed from this host.


---

## Tool Installs (this host)

| Tool | Version | Location |
|---|---|---|
| Rust | 1.100.1 stable | `~/.cargo/bin` |
| Node | 24.15.0 | `C:\Program Files\nodejs` |
| Java | 17.0.20 LTS | system |
| ADB | 37.0.1 | `%LOCALAPPDATA%\Android\Sdk\platform-tools` |
| Emulator | 37.1.11 (SDK) | `%LOCALAPPDATA%\Android\Sdk\emulator` |
| cmdline-tools | 17093898 | `%LOCALAPPDATA%\Android\Sdk\cmdline-tools\latest` |
| android CLI | 1.1.17205650 | (downloaded, on-demand) |
| System image | android-35 google_apis x86_64 r09 | `Sdk\system-images\android-35\google_apis\x86_64` |
| AVD | Pixel_9_API_35 | `~\.android\avd\Pixel_9_API_35.avd` |
| Maestro | 2.14.0 | `C:\Users\wbkardo-pc1\tools\maestro\maestro` |
| scrcpy | 5.2 | `C:\Users\wbkardo-pc1\tools\scrcpy\scrcpy-win64-v5.2` |

---

## Git History (tip)

```
(17 commits total on main; top entries below)
E2E closeout commit — D-1 closed, 111 tests, stdin/avdmanager fixes
a6cf0a5  Tools: add discover_maestro + discover_scrcpy (both verified on host)
d36b061  Add discover_maestro to droidfoundry-adb
c05dd01  Move MCP client test into tests/mcp/
c857c49  Fix flaky job order test + add MCP client integration test
d728950  Phase 14-16: Final STATUS.md
c182cea  Phase 11-13: MCP server, CLI, Tauri scaffold, sample flows
8ca6730  Phase 6-10: Emulator, device registry, jobs, diagnostics
b58fcf1  Phase 5-6: Events, artifacts, protocol schemas, CI
efae41d  Phase 5: ADB integration
bd72c57  Phase 3-4: Process supervisor, safety engine, config
68e708c  Phase 3-4: Rust workspace scaffold + domain models
8166160  Phase 1: Architecture docs, plan, tasks, milestones
e2efacc  Phase 0: Initial audit
```
