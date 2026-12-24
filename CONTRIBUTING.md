# Contributing to DroidFoundry

Thank you for your interest in contributing!

## Getting Started

1. Fork the repository
2. Clone your fork
3. Read `docs/development/SETUP.md` and `docs/development/BUILDING.md`
4. Set up the development environment (Rust, Node, Android SDK, Java)
5. Run the test suite: `cargo test && pnpm test`

## Branch Conventions

- `main` — protected; PRs only
- `feat/<short-description>` — new features
- `fix/<short-description>` — bug fixes
- `docs/<short-description>` — documentation changes

## Code Style

- **Rust:** `cargo fmt` + `cargo clippy` (no warnings)
- **TypeScript:** ESLint + Prettier (config in `pnpm-workspace.yaml`)
- **Commit messages:** Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`)

## Testing

Every PR must:
- Pass `cargo test` and `pnpm test`
- Pass `cargo clippy -- -D warnings`
- Not introduce new `unsafe` blocks without a documented safety argument
- Include tests for new domain logic (state machines, safety checks, error mapping)

## Safety

- Do not add code that bypasses the safety engine
- Do not expose raw shell execution as a normal tool
- Do not add telemetry
- Do not add network endpoints without loopback binding and explicit documentation

## Issues

- Use clear titles: `[Area] Symptom`
- Include: OS, DroidFoundry version, reproduction steps, expected vs actual
- Security vulnerabilities: see `SECURITY.md` — do not file public issues
