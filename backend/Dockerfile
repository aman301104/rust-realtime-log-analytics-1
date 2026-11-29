# Stage 1: Build
FROM rust:1.87-slim AS builder

WORKDIR /app

# Install build deps for linking
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy manifests first for layer caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Copy real source & migrations
COPY src/ src/
COPY migrations/ migrations/

# Touch main.rs so cargo rebuilds it (not the cached dummy)
RUN touch src/main.rs
RUN cargo build --release

# Stage 2: Minimal runtime image
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/backend /usr/local/bin/backend

ENV PORT=8080
EXPOSE 8080

CMD ["backend"]
