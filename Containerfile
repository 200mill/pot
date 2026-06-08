# Build stage
FROM docker.io/library/rust:1-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

# Runtime stage
FROM docker.io/library/debian:stable-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/pot /usr/local/bin/pot
# Persist the SQLite database under /data (mount a volume here).
ENV DATABASE_URL=sqlite:/data/pot.db?mode=rwc
VOLUME ["/data"]
CMD ["pot"]
