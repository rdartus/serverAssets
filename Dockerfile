# syntax=docker/dockerfile:1

FROM rust:1-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /app

# Dependency caching layer (Cargo.lock* allows building before a lockfile is committed).
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

# Real application build (includes embedded fallback SVG).
COPY assets ./assets
COPY src ./src
RUN touch src/main.rs \
    && cargo build --release \
    && strip target/release/server-assets

FROM gcr.io/distroless/static-debian12:nonroot

COPY --from=builder /app/target/release/server-assets /usr/local/bin/server-assets

USER nonroot:nonroot

EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/server-assets"]
