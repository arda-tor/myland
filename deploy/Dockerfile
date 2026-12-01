# syntax=docker/dockerfile:1.7

FROM rust:1.86-slim-bookworm AS builder

WORKDIR /workspace

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace manifests first for dependency caching
COPY Cargo.toml Cargo.lock* rustfmt.toml ./
COPY crates/myland-core/Cargo.toml crates/myland-core/Cargo.toml
COPY crates/myland-local/Cargo.toml crates/myland-local/Cargo.toml
COPY apps/server/Cargo.toml apps/server/Cargo.toml

# Copy sources needed by myland-server
COPY crates/myland-core crates/myland-core
COPY crates/myland-local crates/myland-local
COPY apps/server apps/server

RUN cargo build --release --locked -p myland-server --bin myland-server || \
    cargo build --release -p myland-server --bin myland-server

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 myland \
    && useradd --system --uid 10001 --gid myland --home-dir /app --shell /usr/sbin/nologin myland \
    && mkdir -p /app/data/blobs \
    && chown -R myland:myland /app

WORKDIR /app

COPY --from=builder /workspace/target/release/myland-server /usr/local/bin/myland-server

USER myland:myland

ENV HOST=0.0.0.0 \
    PORT=8080 \
    STORAGE_DIR=/app/data/blobs \
    AUTO_MIGRATE=true \
    RUST_LOG=info,myland_server=info,tower_http=info

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/api/v1/health || exit 1

ENTRYPOINT ["/usr/local/bin/myland-server"]
