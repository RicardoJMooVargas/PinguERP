FROM rust:1.86-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY crates ./crates
COPY server ./server
# Provide minimal stub for apps/pingu-app workspace member so Cargo workspace resolves cleanly
COPY apps/pingu-app/src-tauri/Cargo.toml ./apps/pingu-app/src-tauri/Cargo.toml
RUN mkdir -p apps/pingu-app/src-tauri/src && echo "pub fn run() {}" > apps/pingu-app/src-tauri/src/lib.rs && echo "fn main() {}" > apps/pingu-app/src-tauri/src/main.rs

RUN cargo build --release -p pingu-sync-gateway

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/pingu-sync-gateway /usr/local/bin/pingu-sync-gateway

ENV PINGU_SYNC_ADDR=0.0.0.0:8787
ENV PINGU_SYNC_DATA_DIR=/data
EXPOSE 8787
VOLUME ["/data"]

CMD ["pingu-sync-gateway"]
