# Contributing

Thanks for improving the ftooling vertical template.

The shared way of working (issues, `/assign` and `/unassign`, pull requests,
review and merge) is defined once in the organization
[CONTRIBUTING.md](https://github.com/ftooling/.github/blob/main/CONTRIBUTING.md).
This file holds only the technical rules for a derived vertical.

## Development checks

```bash
just check
just workflows
just deny
```

`just check` runs `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`, the Python hydration test, and the repository hygiene
script (zero em-dash characters, zero committed secrets).

## Rules

- Use edition 2024 and keep `unsafe_code = "forbid"` in every crate.
- Do not add `chrono`; time handling uses `jiff`.
- Keep MCP tool schemas locked: intentional changes regenerate
  `schema-lock.json` in the same pull request and explain the schema diff.
- Keep every executable, MCP bridge command, and panel action command a bare
  name. Argument vectors are passed verbatim without a shell.
- No em-dash characters (U+2014) in source, docs, comments or commits.
- New behaviour needs a test. Security-relevant changes need a negative test
  proving the fail-closed path.

## License

By contributing you agree that your contributions are licensed under
AGPL-3.0-or-later.
