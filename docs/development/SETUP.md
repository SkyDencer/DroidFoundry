# DroidFoundry — Development Setup

**Target:** Windows 10/11 x64  
**Last updated:** 2026-12-24

---

## Prerequisites

| Requirement | Minimum | Verified on Host |
|---|---|---|
| Windows | 10 22H2 / 11 | ✅ 10.0.22621 |
| RAM | 8 GB | ✅ 16 GB |
| CPU | 4 cores x86_64 | ✅ i5-6500T |
| Android SDK | Latest stable | ✅ Installed |
| Java | 17+ | ✅ 17.0.20 |
| Node.js | 18 LTS+ | ✅ 24.15.0 |
| Rust | stable | ✅ 1.100.1 |
| MSVC Build Tools | VS 2022 | ✅ Installed |
| WebView2 | Latest Runtime | ✅ (Win11 default) |

---

## Step 1: Verify Android SDK

```powershell
# Check SDK is accessible
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" version

# Check emulator binary exists
Test-Path "$env:LOCALAPPDATA\Android\Sdk\emulator\emulator.exe"
```

> DroidFoundry auto-discovers the SDK — `ANDROID_HOME` is not required.

## Step 2: Verify Java (for Maestro)

```powershell
java -version
# Expected: 17.x.x
```

Maestro requires Java 11+. If JDK is not in PATH:

```powershell
# Option A: set JAVA_HOME
$env:JAVA_HOME = "C:\Program Files\Java\jdk-17"
# Option B: install via Chocolatey
choco install temurin17 -y
```

## Step 3: Verify Rust

```powershell
# Ensure cargo is in PATH
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo --version
# Expected: 1.100.1
```

If not installed:
```powershell
# Download and run the Windows installer
Invoke-WebRequest -Uri "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe" -OutFile "$env:TEMP\rustup-init.exe"
& "$env:TEMP\rustup-init.exe" -y --default-toolchain stable --profile minimal
```

## Step 4: Verify Node.js + pnpm

```powershell
node --version
# Expected: 18+

# pnpm (already in Node.js directory on this host)
pnpm --version
```

If pnpm is not available:
```powershell
npm install -g pnpm
```

## Step 5: Install scrcpy (optional, for Live Viewer)

```powershell
# Download latest Windows binary from:
# https://github.com/Genymobile/scrcpy/releases
# Extract to: C:\Tools\scrcpy\
# Add to PATH:
$env:PATH = "C:\Tools\scrcpy;$env:PATH"
scrcpy --version
```

## Step 6: Install Maestro (optional, for E2E tests)

```powershell
# Option A: via npm
npm install -g maestro

# Option B: download CLI from:
# https://docs.maestro.mobile.dev/installation
maestro --version
```

## Step 7: Clone the Repository

```powershell
git clone https://github.com/SkyDencer/DroidFoundry.git
cd DroidFoundry
```

## Step 8: Install TypeScript Dependencies

```powershell
pnpm install
```

## Step 9: Build Rust Workspace

```powershell
cargo build
```

> First build will take 5–10 minutes. Subsequent builds are incremental.

## Step 10: Run Tests

```powershell
cargo test
pnpm test
```

## First-Run Check

After building, run the doctor command:

```powershell
cargo run -p droidfoundry-cli -- doctor
```

This will:
1. Detect Android SDK location
2. Check ADB version
3. List connected devices
4. Report missing optional tools
5. Write a diagnostic report

---

## Troubleshooting

### `adb` not found
```powershell
# Add platform-tools to PATH
$env:PATH = "$env:LOCALAPPDATA\Android\Sdk\platform-tools;$env:PATH"
```

### Rust linker error (`link.exe not found`)
```powershell
# Ensure VS Build Tools are installed with "Desktop development with C++"
# Then run from a VS Developer Command Prompt, or:
& "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" x64
```

### Tauri build fails: WebView2 not found
```powershell
# Download and install the WebView2 Evergreen Runtime
# https://developer.microsoft.com/en-us/microsoft-edge/webview2/
```

### Maestro flow fails: "device not found"
```powershell
# Ensure an emulator is running
adb devices
# Pass the serial explicitly:
maestro test --device emulator-5554 flow.yaml
```
