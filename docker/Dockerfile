# Stage 1: Build React Frontend (apps/web)
FROM node:22-alpine AS frontend-builder
WORKDIR /app/apps/web

COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci

COPY apps/web/ ./
RUN npm run build

# Stage 2: Build Rust Workspace (embeds apps/web/dist via rust-embed)
FROM rust:1-bookworm AS backend-builder
WORKDIR /app

COPY Cargo.toml ./
COPY crates ./crates
COPY --from=frontend-builder /app/apps/web/dist ./apps/web/dist

RUN cargo build --release -p prism-server

# Stage 3: Minimal Runtime Image
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --shell /bin/bash prism
WORKDIR /app
COPY --from=backend-builder /app/target/release/prism /usr/local/bin/prism

USER prism

ENV PRISM_HOST=0.0.0.0 \
    PRISM_PORT=3003 \
    RUST_LOG=prism=info,tower_http=info

EXPOSE 3003

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3003/api/info || exit 1

ENTRYPOINT ["/usr/local/bin/prism"]
