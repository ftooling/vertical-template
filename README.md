# Vertical

Reusable ftooling vertical pack template for `fcode`: a Cargo workspace with a
core contract crate, a working stdio MCP server built on `rmcp`, a SHA-256
schema lock, an `fcode-plugin.toml` v2 Vertical Pack manifest, declarative UI
panel snapshots, CI, hygiene checks and a hydration script.

## Hydrate a new vertical

```bash
python3 scripts/init-vertical.py \
  --slug acme \
  --playful 'f*ckacme' \
  --accent '#84CC16' \
  --display-name acme \
  --tagline 'Acme vertical pack for fcode'

cd acme
just check
cargo run -p acme-mcp -- --print-panel status
```

The hydrator copies this tree, renames `vertical-core` / `vertical-mcp` and
the `vertical_*` identifiers to the new slug, rewrites the plugin manifest,
derives accessible ink colours from `--accent` when explicit inks are not
passed, runs `cargo fmt --all` when cargo and rustfmt are available so the
fresh repository passes `cargo fmt --all -- --check` immediately, and drops
the hydrator itself from the generated repository.

Run the scaffold tests:

```bash
python3 scripts/test_init_vertical.py
cargo test -p vertical-mcp --test hydrate_template
```

## Layout

```text
Cargo.toml                         workspace: crates/*
crates/vertical-core/              identity validation + panel wire contract
crates/vertical-mcp/               rmcp stdio server, schema-lock.json, tests
plugin/fcode-plugin.toml           fcode-plugin.toml v2 Vertical Pack manifest
plugin/prompts/system.md           vertical system prompt
docs/VERTICAL_PACK_V2.md           manifest contract
docs/PANEL_JSON_CONTRACT.md        shared panel snapshot wire contract
scripts/init-vertical.py           hydration script
scripts/test_init_vertical.py      hydration unit test
scripts/check-repo-hygiene.sh      em-dash and secret-leak gate
.github/workflows/ci.yml           SHA-pinned CI
deny.toml                          license allowlist, chrono ban
justfile                           fmt, clippy, test, deny, hygiene
```

## MCP tools

| Tool | Purpose |
| :--- | :--- |
| `panel_snapshot` | Returns one of five bounded panel snapshots selected by `panel` |
| `vertical_info` | Returns identity metadata, server name and version |

Regenerate the reviewed lock after an intentional schema change:

```bash
cargo run -q -p vertical-mcp -- --print-schema-lock > crates/vertical-mcp/schema-lock.json
cargo test -p vertical-mcp --test schema_lock
```

The server refuses to start when a tool schema no longer matches
`schema-lock.json`.

## Checks

```bash
just check          # fmt, clippy -D warnings, tests, script test, hygiene
just workflows      # actionlint + zizmor
just deny           # cargo deny check
```

All Cargo invocations use `CARGO_BUILD_JOBS=2` by default.

## Branding in generated packs

- Obsidian Dark surfaces: `#090D12`; Bone Light surfaces: `#F4F5F7`.
- One surgical accent per vertical; define `accent_hex`, `accent_ink_dark` and
  `accent_ink_light` in `[vertical]`.
- The template ships Steel Slate defaults: `#64748B` accent, `#94A3B8` ink on
  Obsidian Dark (`#090D12`) and `#475569` ink on Bone Light (`#F4F5F7`), both
  at WCAG AA contrast or better. Hydrate with `--accent` to change them.
- Formal names in binaries, package ids, URLs and metadata; playful `f*ck...`
  wordmarks only in product surfaces.

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
