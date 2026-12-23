# Security Policy

## Supported versions

Security fixes land on the `main` branch. Generated verticals inherit this
policy and should replace the contact channel with their own private advisory
workflow.

## Reporting a vulnerability

Do not open a public issue for a suspected vulnerability. Use the repository's
private GitHub security advisory form and include:

- affected component and version or commit,
- reproduction steps or a proof of concept,
- impact assessment and any known preconditions,
- whether you need coordinated disclosure timing.

## Design commitments

- **Fail closed.** Tool schema drift, invalid manifests, unsafe executables,
  and oversized panel snapshots are rejected at the boundary.
- **No shell construction.** Plugin commands, MCP bridge commands, and panel
  action commands are executable names plus an argument vector.
- **Untrusted input stays data.** Tool arguments are validated against locked
  JSON schemas before handlers run.
- **No secrets in logs or ledgers.** Generated verticals must redact secret
  material before persisting or reporting it.

## Scope

This template ships no network probes and no offensive tooling. Verticals
built from it must publish their own authorization model and scope guard before
exposing any active capability.
