# DroidFoundry Security Policy

## Reporting a Vulnerability

**Do not file public issues for security vulnerabilities.**

Report security issues privately:

- **Email:** security@droidfoundry.dev (to be configured)
- **Preferred:** GitHub private advisory (via repository Security tab)

Please include:
- Description of the vulnerability
- Steps to reproduce
- Affected version(s)
- Suggested mitigation (optional)

We aim to respond within **48 hours** and resolve within **30 days**.

## Supported Versions

| Version | Status |
|---|---|
| Latest release | ✅ Supported |
| Previous release | ✅ Supported (security fixes only) |
| 0.x pre-releases | ⚠️ Best effort |

## Threat Model

See [`docs/security/THREAT_MODEL.md`](docs/security/THREAT_MODEL.md) for the full threat model covering:

- Local process execution
- ADB trust boundary
- MCP client access
- IPC security
- Physical device exposure
- Destructive operation risks
- Artifact access
- Dependency supply chain
- Telemetry
- Untrusted APK risks

## Default Security Posture

DroidFoundry follows a **fail-closed** design:

| Control | Default |
|---|---|
| Device type | Emulator-only (physical devices disabled) |
| Shell execution | No unrestricted shell; typed operations only |
| Destructive operations | Require explicit approval token |
| Telemetry | Disabled |
| Network exposure | None (local IPC only) |
| scrcpy viewer | Loopback binding only |
| Artifact access | Path-traversal-protected |
