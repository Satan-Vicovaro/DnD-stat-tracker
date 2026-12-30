FROM rust:1-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    clang \
    lld \
    python3 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown

WORKDIR /src
COPY . .

# Build release Wasm frontend
RUN CC_wasm32_unknown_unknown=clang \
    CFLAGS_wasm32_unknown_unknown="-nostdlib" \
    cargo build -p app-web --target wasm32-unknown-unknown --release \
    && cp target/wasm32-unknown-unknown/release/app_web.wasm web/app.wasm

# Build release Rust backend
RUN cargo build -p app-server --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /src/target/release/app-server /app/app-server
COPY --from=builder /src/target/release/migrate_legacy /app/migrate_legacy
COPY --from=builder /src/web /app/web

RUN mkdir -p /app/data

ENV HOST=0.0.0.0
ENV PORT=8000
ENV DB_PATH=/app/data/giera_kajzera.sqlite
ENV WEB_DIR=/app/web

EXPOSE 8000
CMD ["/app/app-server"]
