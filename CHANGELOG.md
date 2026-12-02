# Changelog

This file records user- and operator-facing changes to OVIS by release. Each
entry summarizes what changed; the linked pull request or commit holds the full
context.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- Upgraded the multi-stage container build to `node:26-trixie-slim`,
  `rust:1-slim-trixie`, and `debian:trixie-slim` pinned by immutable SHA-256
  digests, with `apt-get upgrade -y` in the runtime stage, strict `npm ci`
  (removing the `npm install` fallback), and BuildKit cache mounts for Cargo.
- Hardened CI and supply-chain pipelines: SHA-pinned every GitHub Action,
  disabled credential persistence on checkouts, added `Workflow Security Lint`
  (`zizmor` and `actionlint`), added container Grype vulnerability scanning,
  added fork-PR-safe CodeQL (`actions`, `javascript-typescript`, `rust`) and
  OpenSSF Scorecard workflows, tightened tag releases to `v*.*.*` with
  `origin/main` ancestry verification and provenance-attested release archives,
  and configured weekly Monday Dependabot updates with a 7-day cooldown and
  grouped security updates across Cargo, npm, GitHub Actions, and Docker.
- Updated Rust and UI dependencies and resolved RustSec advisories (#53),
  removing unmaintained and vulnerable transitive packages (`npm audit` clean).

### Added

- Added dynamic LLM model discovery and capability filtering in `ovis-llm`
  (#33), filtering non-chat modalities while preserving embedding models,
  deduplicating snapshot aliases, and improving Gemini thinking-level fallback.
- Added explorer keyboard preset shortcuts, detail/chunk prefetching, and fleet
  health indicators in the web UI (#34).
- Added `.nvmrc` pinning Node.js `26` and project community health files
  (`SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, and issue/PR templates).

### Changed

- Upgraded the web UI toolchain to Node.js 26, TypeScript 7.0, Oxlint (replacing
  ESLint/`typescript-eslint` cleanly for TS 7 compatibility), `jsdom` 31, and
  `@testing-library/jest-dom` 8.

### Fixed

- Hardened UI number/date formatters against null and edge values (#34).

## [1.0.3] - 2026-08-16

### Changed

- Bumped workspace crate and UI package versions to `1.0.3` (#22).

### Fixed

- Enabled vertical scrolling and bottom clearance padding on the `/prune` and
  `/models` views inside the viewport-locked `AppShell` (#21).

## [1.0.2] - 2026-08-07

### Changed

- Consolidated Rust major updates (`base64` 0.23, `toml` 1.1,
  `metrics-exporter-prometheus` 0.18, `directories` 6), GitHub Actions updates
  (`checkout` v7, `setup-node` v7, `setup-buildx-action` v4,
  `metadata-action` v6, `build-push-action` v7), and UI updates (`jsdom` 30
  and minor bumps).

## [1.0.1] - 2026-08-06

### Changed

- Increased the Rust CI job timeout to 45 minutes to accommodate cold-cache
  workspace builds.
- Gated GHCR container image publishing behind passing `rust`, `ui`, and
  `supply chain` checks inside `ci.yml`.

## [1.0.0] - 2026-08-06

### Added

- Connected the review-at-scale pruning surfaces end to end: editable Policy
  Studio with distribution-backed simulation, acceptance sampling, cluster
  pagination, recoverable Trash view with snapshot/vector restore, scan history,
  and the `quality`, `url_junk`, and `url_variant` detectors.
- Added `ovis-llm` provider-agnostic model access and the `/models` screen with
  capability probing and LLM-assisted duplicate cluster and bundle naming.

### Fixed

- Made `ovis.llm_annotation` lookups infallible so Triage and Clusters degrade
  cleanly to mechanical descriptions if annotations are unavailable.
- Fixed `/prune/clusters?method=url` cursor keying, separated duplicate-group
  membership into `ovis.doc_dup_group`, aligned grace-period comparisons to
  Postgres time, fixed `quality_fail_count` re-scan overwrites, wired
  `cross_connector_review_only`, and ensured trash snapshots verify OpenSearch
  chunk capture counts before deleting.

## [0.3.0] - 2026-07-27

### Added

- Added document pruning detectors, staged/grace/reaper deletion lifecycle, and
  CLI/web surfaces.

### Fixed

- Fixed bulk pruning confirmation dialogs to query server-wide recrawl-risk
  counts instead of extrapolating from the current page, removed pre-filled
  confirmation count placeholders, labeled chunk totals accurately, and fixed
  Tailwind primary button contrast across all routes.

## [0.2.0] - 2026-07-27

### Added

- Initial public Apache-2.0 release of OVIS (`ovis-backend`, `ovis` CLI/TUI,
  embedded React web UI, GHCR image publishing, and comprehensive `docs/`).

### Security

- Required `ONYX_ADMIN_EMAIL` explicitly in `scripts/onyx-token.sh` instead of
  defaulting to a personal address, and rotated fixture Postgres credentials.

[Unreleased]: https://github.com/arvarik/ovis/compare/v1.0.3...HEAD
[1.0.3]: https://github.com/arvarik/ovis/releases/tag/v1.0.3
[1.0.2]: https://github.com/arvarik/ovis/releases/tag/v1.0.2
[1.0.1]: https://github.com/arvarik/ovis/releases/tag/v1.0.1
[1.0.0]: https://github.com/arvarik/ovis/releases/tag/v1.0.0
[0.3.0]: https://github.com/arvarik/ovis/releases/tag/v0.3.0
[0.2.0]: https://github.com/arvarik/ovis/releases/tag/v0.2.0
