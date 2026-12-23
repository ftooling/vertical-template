# Changelog

## 0.1.0 - 2026-12-23

- Initial reusable ftooling vertical pack template.
- Cargo workspace with `vertical-core` identity and panel wire contract.
- `rmcp` 3.14 stdio MCP server with `panel_snapshot` and `vertical_info`.
- SHA-256 `schema-lock.json` verification tests.
- `fcode-plugin.toml` v2 Vertical Pack manifest with modes, commands, tools,
  middlewares, MCP bridge and declarative UI panels.
- Hydration script with Python and Rust scaffold tests; freshly hydrated
  repositories are formatted with `cargo fmt --all` and pass the format gate
  immediately.
- Shared `[workspace.lints.rust]` with `unsafe_code = "forbid"` and
  `[workspace.lints.clippy] all = "warn"`, inherited by every crate.
- SHA-pinned CI, `deny.toml` (chrono ban), hygiene gate.
