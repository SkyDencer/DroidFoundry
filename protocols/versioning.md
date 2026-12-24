# DroidFoundry — API Versioning Policy

## Core API (IPC)

- Protocol version is included in the first message on connect: `{"type":"hello","version":1}`
- Clients and server must agree on a compatible version; mismatch → connection refused with error
- Breaking changes to the wire format increment the major version
- Additive changes (new fields, new methods) do NOT require a version bump
- Clients MUST ignore unknown event types (forward compatibility)

## MCP Server

- MCP protocol version follows the MCP specification
- Tool schema changes are additive (new tools) — no breaking changes to existing tools
- Error codes are stable: new codes may be added, existing codes are never repurposed

## Events

- Event schema version is embedded in each event (`"version": 1`)
- New event types may be added without bumping the version
- Payload shape changes for existing event types require a version bump
