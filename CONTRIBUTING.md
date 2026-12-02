# Contributing to OVIS

OVIS is a single-binary observability and control plane for
[Onyx](https://github.com/onyx-dot-app/onyx) page stores. One Rust workspace
provides the data plane, Axum server, pruning engine, LLM probe, and CLI/TUI,
and embeds the React web dashboard at compile time via `rust-embed`.

This guide covers local setup, checks, and pull request expectations. See
[docs/README.md](docs/README.md) for the full user and operations guides, and
[docs/development.md](docs/development.md) for architecture and test-pyramid
details.

## Set up

You need:

- **Rust** (stable toolchain with `clippy` and `rustfmt`)
- **Node.js 26** or later (`.nvmrc` pins `26`)
- **Docker** and `psql` (optional locally, required to run the DB-backed
  integration tests)

```bash
git clone https://github.com/arvarik/ovis.git
cd ovis

# Build the embedded web UI
(cd ui && npm ci && npm run build)

# Start a throwaway Postgres with the captured Onyx schema and fixtures
scripts/test-db.sh up
export OVIS_TEST_DATABASE_URL="$(scripts/test-db.sh dsn)"

# Run the full Rust workspace suite
cargo test --workspace
```

Skipping the UI build is fine when working strictly on backend or CLI code:
`crates/ovis-backend/build.rs` creates an empty `ui/dist` directory so Cargo
still compiles, and `/` responds with `"UI assets are not embedded in this
build"` until `npm run build` runs.

To run against a live Onyx deployment, copy `.env.example` to `.env`, set
`DATABASE_URL` (directly to Postgres, never through pgbouncer) and
`OPENSEARCH_URL`, and start the backend:

```bash
cp .env.example .env
set -a; . ./.env; set +a
cargo run --bin ovis-backend
```

## Repository layout

| Path                   | What it holds                                                        |
| ---------------------- | -------------------------------------------------------------------- |
| `crates/ovis-core`     | Data plane: SQLx queries, OpenSearch/Onyx clients, wire `api_types`  |
| `crates/ovis-backend`  | Axum HTTP/SSE server, background reaper, embedded UI assets          |
| `crates/ovis-cli`      | `ovis` binary — CLI and TUI speaking the HTTP API                    |
| `crates/ovis-prune`    | Pure detection engine: quality gates, MinHash dedup, URL canonical   |
| `crates/ovis-llm`      | Provider-agnostic LLM client and output-constraint handshake probe   |
| `crates/ovis-bench`    | Performance acceptance benchmarks                                    |
| `ui/`                  | React 19 + TypeScript 7 + Tailwind v4 dashboard                      |
| `ops/`                 | Additive Postgres support indexes (`onyx_indexes.sql`)               |
| `tests/fixtures/`      | Captured Onyx Postgres schema and regression-shaped seed fixtures    |
| `docs/`                | Architecture, API, CLI, UI, pruning, operations, troubleshooting     |

## Common commands

| Command                                              | What it does                                                |
| ---------------------------------------------------- | ----------------------------------------------------------- |
| `cargo fmt --all --check`                            | Check Rust formatting (`cargo fmt --all` applies fixes)     |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lint all Rust crates, tests, and examples                |
| `cargo test --workspace`                             | Run Rust unit and (when `OVIS_TEST_DATABASE_URL` is set) DB tests |
| `cargo deny check advisories bans licenses sources`  | Check Rust advisories, bans, licenses, and sources          |
| `(cd ui && npm run typecheck)`                       | Run TypeScript 7 typechecking (`tsc -b --noEmit`)           |
| `(cd ui && npm run lint)`                            | Run Oxlint across `ui/src`                                  |
| `(cd ui && npm run lint:tokens)`                     | Verify no raw Tailwind palette scales or inline hex colors  |
| `(cd ui && npm test)`                                | Run Vitest UI unit tests                                    |
| `(cd ui && npm run build)`                           | Typecheck and bundle `ui/dist` with Vite                    |

## Make a change

1. Branch from `main` and open your pull request targeting `main`.
2. Keep one logical change per pull request.
3. Add or update tests alongside code changes. Do not weaken existing checks
   or add `OVIS_TEST_DATABASE_URL` skip workarounds — CI sets
   `OVIS_REQUIRE_TEST_DATABASE=1` so DB suites fail loudly if Postgres is down.
4. Keep documentation true: update the relevant guide in `docs/` when behavior
   changes, and add a short operator-facing note under `[Unreleased]` in
   `CHANGELOG.md` when user-visible behavior changes.

## Project conventions

- **No fabricated data, ever.** Never add sample fallbacks or synthetic counts;
  render uncertainty honestly (`total_exact`, `chunk_count: null`, `degraded`).
- **One wire contract.** Keep `ui/src/api/types.ts` aligned field-for-field
  (including nullability) with `ovis-core::api_types`.
- **Direct Postgres only.** Connect directly to Postgres, never through
  pgbouncer transaction pooling; keep Onyx park sentinels intact; never add
  bulk crawl triggers across all connectors.
- **UI design tokens.** Use CSS tokens from `ui/src/styles/theme.css` (`npm run
  lint:tokens` fails on raw Tailwind palette scales or inline hex colors), and
  keep one responsive component tree across mobile and desktop viewports.
- **Formatting and source-reading tests.** Always re-run `cargo test --workspace`
  after running `cargo fmt --all`; several backend structural tests inspect
  source files directly.

## Continuous integration and security checks

`.github/workflows/ci.yml` runs on pull requests into `main`, pushes to `main`,
and `v*.*.*` release tags:

- `rust`: formatting, Clippy (`-D warnings`), and `cargo test --workspace`
  against Postgres 15 loaded with `tests/fixtures/onyx_schema.sql`,
  `tests/fixtures/seed.sql`, and `ops/onyx_indexes.sql`.
- `ui`: `npm ci`, `npm audit --audit-level=low`, TypeScript 7 typecheck, Oxlint,
  design-token check, Vitest, and Vite production build.
- `supply chain`: `cargo deny check advisories bans licenses sources`.
- `Workflow Security Lint (zizmor · actionlint)`: audits workflow definitions
  and Dependabot config.
- `Docker Build & Runtime Smoke` (on PRs): builds the multi-stage container
  image, smoke-tests the binaries, and runs Grype against fixed high and
  critical CVEs.
- `publish image` and `scan-image` (on `main` and `v*.*.*` tags): pushes the
  image to GHCR, attaches build provenance attestation, and uploads Grype
  SARIF results to GitHub Code Scanning.
- `Publish GitHub Release` (on `v*.*.*` tags reachable from `origin/main`):
  creates a signed source tarball, provenance bundle, and GitHub Release.

`.github/workflows/codeql.yml` runs fork-PR-safe CodeQL analysis across
`actions`, `javascript-typescript`, and `rust`. `.github/workflows/scorecard.yml`
runs OpenSSF Scorecard on `main`. `.github/dependabot.yml` opens grouped weekly
updates every Monday with a 7-day release cooldown.

## Questions and problems

Open an [issue](https://github.com/arvarik/ovis/issues/new/choose) for bugs or
feature proposals, or contact the maintainer at
[arvind.arikatla@gmail.com](mailto:arvind.arikatla@gmail.com). For security
issues, follow [SECURITY.md](SECURITY.md) and never post details publicly.

## License

OVIS is licensed under the [Apache License 2.0](LICENSE). All contributions
are submitted under the same license.
