# syntax=docker/dockerfile:1
# Dwubój API — multi-stage, release z lto (ARCHITEKTURA.md pkt 7).
FROM rustlang/rust:nightly-slim AS builder
WORKDIR /app
# Najpierw same manifesty — cache warstwy zależności.
# (Cargo.lock generuje się przy pierwszym buildzie z dostępem do crates.io.)
COPY Cargo.toml rust-toolchain.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/dwuboj-api ./dwuboj-api
# Migracje są wbudowane w binarkę (sqlx::migrate!), ale zostawiamy je też na dysku.
COPY migrations ./migrations
ENV PORT=8080
EXPOSE 8080
USER nobody
CMD ["./dwuboj-api"]
