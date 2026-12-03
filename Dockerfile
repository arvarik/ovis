# Multi-stage build for the OVIS single-binary image.
#
# The UI is compiled first and embedded into the Rust binary by `rust-embed`, so
# the runtime image is one static-ish executable plus CA certificates.

# ---------------------------------------------------------------------------
# Stage 1 — the web UI
# ---------------------------------------------------------------------------
FROM node:26-trixie-slim@sha256:0266f6c9d930c7e62881a56f737231ea23fc02b0e96703da0784a09032f71389 AS ui-builder
WORKDIR /app/ui

COPY ui/package*.json ./
RUN npm ci

COPY ui/ ./
RUN npm run build

# ---------------------------------------------------------------------------
# Stage 2 — Rust toolchain + cargo-chef base
# ---------------------------------------------------------------------------
FROM rust:1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS chef
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    git \
    curl \
    xz-utils \
    && rm -rf /var/lib/apt/lists/*

ARG TARGETARCH
ARG CARGO_CHEF_VERSION=0.1.78
RUN set -eu; \
    arch="${TARGETARCH:-$(dpkg --print-architecture)}"; \
    case "${arch}" in \
      amd64) \
        triple="x86_64-unknown-linux-gnu"; \
        sha256="70ef940ef90d04d122f0176fdb8d6c39069191b484a1eaa29b327370c2e1c3c0" ;; \
      arm64) \
        triple="aarch64-unknown-linux-gnu"; \
        sha256="a47e13fba89c2895f5a5c3d0844acd2a5fd416eceb3a6f9dfb26e28155099f4e" ;; \
      *) echo "Unsupported architecture: ${arch}" >&2; exit 1 ;; \
    esac; \
    url="https://github.com/LukeMathWalker/cargo-chef/releases/download/v${CARGO_CHEF_VERSION}/cargo-chef-${triple}.tar.xz"; \
    curl -fsSL "$url" -o /tmp/cargo-chef.tar.xz; \
    echo "${sha256}  /tmp/cargo-chef.tar.xz" | sha256sum -c -; \
    tar -xJf /tmp/cargo-chef.tar.xz --strip-components=1 -C /usr/local/cargo/bin "cargo-chef-${triple}/cargo-chef"; \
    rm -f /tmp/cargo-chef.tar.xz; \
    cargo chef --version

# ---------------------------------------------------------------------------
# Stage 3 — cargo-chef dependency planner
# ---------------------------------------------------------------------------
FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo chef prepare --recipe-path recipe.json

# ---------------------------------------------------------------------------
# Stage 4 — compiled workspace dependencies (cached OCI layer)
# ---------------------------------------------------------------------------
FROM chef AS cacher
COPY --from=planner /app/recipe.json recipe.json
# Keep /app/target in this OCI layer (no type=cache mount on /app/target) so
# Buildx `type=gha` persists compiled third-party crates across CI runners.
RUN --mount=type=cache,id=ovis-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=ovis-cargo-git,target=/usr/local/cargo/git \
    cargo chef cook --release --locked --bin ovis-backend --bin ovis --recipe-path recipe.json

# ---------------------------------------------------------------------------
# Stage 5 — the Rust binaries
# ---------------------------------------------------------------------------
FROM cacher AS rust-builder

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY ops ./ops
COPY tests ./tests

# rust-embed reads ui/dist at compile time, so it must exist before the build.
COPY --from=ui-builder /app/ui/dist ./ui/dist

# Build info comes from the environment here: the build context carries no git
# metadata, and `build.rs` falls back to "unknown" rather than failing.
# Declared after `cacher` and source copies so per-commit OVIS_GIT_SHA values
# do not invalidate the cooked dependency or source layers.
ARG OVIS_GIT_SHA=unknown
ENV OVIS_GIT_SHA=${OVIS_GIT_SHA}

# Both binaries: the server, and the CLI (which also embeds the UI).
# Registry and git downloads stay in BuildKit cache mounts, and `/app/target`
# is cleaned after copying the finished binaries so Buildx `mode=max` does not
# re-export a duplicate target directory for this per-commit layer.
RUN --mount=type=cache,id=ovis-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=ovis-cargo-git,target=/usr/local/cargo/git \
    cargo build --release --locked --bin ovis-backend --bin ovis \
    && cp /app/target/release/ovis-backend /usr/local/bin/ovis-backend \
    && cp /app/target/release/ovis /usr/local/bin/ovis \
    && rm -rf /app/target

# ---------------------------------------------------------------------------
# Stage 6 — runtime
# ---------------------------------------------------------------------------
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0 AS runtime
WORKDIR /app

RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3t64 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Run unprivileged: nothing here needs root.
RUN useradd --system --create-home --shell /usr/sbin/nologin ovis

COPY --from=rust-builder /usr/local/bin/ovis-backend /usr/local/bin/ovis-backend
COPY --from=rust-builder /usr/local/bin/ovis /usr/local/bin/ovis
# The index migration ships with the image so it can be applied from here.
COPY --from=rust-builder /app/ops /app/ops

# No credentials are baked in. DATABASE_URL and OPENSEARCH_URL are *required* and
# the server exits non-zero with a clear message if they are unset — a default
# would only ever point at the wrong database.
ENV OVIS_HOST=0.0.0.0
ENV OVIS_PORT=8080

USER ovis
EXPOSE 8080

# /api/v1/system/health answers 503 when a dependency is down, so this check is
# meaningful. The previous one hit an endpoint that returned 200 even when
# Postgres was dead.
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
  CMD curl -fsS http://localhost:8080/api/v1/system/health >/dev/null || exit 1

# SIGTERM is honoured: in-flight requests drain, bounded by
# OVIS_SHUTDOWN_GRACE_SECS.
STOPSIGNAL SIGTERM

ENTRYPOINT ["ovis-backend"]
