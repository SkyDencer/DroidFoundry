# DroidFoundry — Building Guide

**Last updated:** 2026-12-24

---

## Prerequisites

See [`SETUP.md`](SETUP.md) for full environment setup.

---

## Rust Workspace

The Rust workspace is rooted at `Cargo.toml` in the repository root.

```bash
# Build all crates
cargo build

# Build with release optimizations
cargo build --release

# Run all tests
cargo test

# Run clippy (no warnings allowed)
cargo clippy -- -D warnings

# Format check
cargo fmt --check

# Build a specific crate
cargo build -p droidfoundry-core
```

### Target Directory Override

To avoid filling C: with build artifacts (recommended on this host):

```toml
# .cargo/config.toml
[build]
target-dir = "G:\\.cargo-target"
```

---

## TypeScript Workspaces

### MCP Server

```bash
# Install dependencies (from repo root)
pnpm install

# Build mcp-server
pnpm --filter mcp-server build

# Run in dev mode (watch)
pnpm --filter mcp-server dev

# Run tests
pnpm --filter mcp-server test

# Lint
pnpm --filter mcp-server lint
```

### Tauri Desktop App

```bash
# Install dependencies
pnpm install

# Build the frontend (Vite/React)
pnpm --filter desktop build

# Run the desktop app in dev mode
pnpm --filter desktop tauri dev

# Build release binaries
pnpm --filter desktop tauri build

# Run tests
pnpm --filter desktop test
```

---

## Full Build Pipeline

```bash
# 1. Rust workspace
cargo build --release

# 2. TypeScript workspaces
pnpm install
pnpm --filter mcp-server build
pnpm --filter desktop build

# 3. Tauri desktop bundle (Windows installer)
pnpm --filter desktop tauri build -- --bundle msi
```

---

## CI Commands

The GitHub Actions workflow (`.github/workflows/ci.yml`) runs:

```bash
# Rust
cargo fmt --check
cargo clippy -- -D warnings
cargo test

# TypeScript
pnpm install
pnpm --filter mcp-server build
pnpm --filter mcp-server test
pnpm --filter desktop build
pnpm --filter desktop test
```

---

## Artifacts

| Artifact | Location |
|---|---|
| Rust release binaries | `target/release/` (or `G:\.cargo-target\release\`) |
| MCP server bundle | `apps/mcp-server/dist/` |
| Desktop installer (MSI) | `apps/desktop/src-tauri/target/release/bundle/msi/` |
| Test reports | `target/` (per test run) |

---

## Build Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `link.exe not found` | MSVC not in PATH | Run from VS Developer Prompt or `vcvarsall.bat x64` |
| `WebView2 runtime not found` | WebView2 not installed | Install from Microsoft |
| `cargo: could not compile` | Missing dependency | `cargo build` to populate registry |
| pnpm `EACCES` | Permission denied | Run as admin or fix Node install permissions |
| Tauri build fails | `wv2.dll` missing | Ensure WebView2 runtime is installed |
