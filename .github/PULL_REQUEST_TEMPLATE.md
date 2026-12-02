## What changes and why

<!-- Summarize what this pull request changes, why it is needed, and any operational or Onyx schema impact. -->

## Verification

<!-- List the exact commands you ran and their outcomes (for example Rust tests with Postgres, clippy, cargo-deny, and UI checks). Note anything that did not run. -->

## Checklist

- [ ] Targets `main` with one focused change
- [ ] `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass
- [ ] `cargo test --workspace` passes (including DB-backed suites with `OVIS_TEST_DATABASE_URL` when touching queries, schema, or API behavior)
- [ ] `cargo deny check advisories bans licenses sources` passes
- [ ] UI checks pass in `ui/` (`npx tsc -b --noEmit`, `npm run lint`, `npm run lint:tokens`, `npm test`, `npm run build`)
- [ ] Relevant guides in `docs/` and `[Unreleased]` in `CHANGELOG.md` are updated when user- or operator-facing behavior changes
