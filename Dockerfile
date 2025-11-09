# Multi-stage build for production deployment
FROM rust:1.91.0-alpine3.22 AS chef

# Install cargo-chef for better dependency caching
RUN apk add --no-cache musl-dev && \
    cargo install cargo-chef

WORKDIR /usr/src/app

# Plan stage - analyze dependencies
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Build stage
FROM chef AS builder

# Add musl target for static linking
RUN rustup target add x86_64-unknown-linux-musl

# Copy the recipe from planner
COPY --from=planner /usr/src/app/recipe.json recipe.json

# Build dependencies - this layer will be cached unless dependencies change
ENV RUSTFLAGS="-C target-feature=+crt-static"
RUN cargo chef cook --release --target x86_64-unknown-linux-musl --recipe-path recipe.json

# Now copy the actual source code
COPY . .

# Build the real application (dependencies are already cached)
RUN cargo build --release --target x86_64-unknown-linux-musl

# Runtime stage - use distroless for minimal attack surface
FROM gcr.io/distroless/static-debian12:nonroot

# Copy binary from builder (musl target)
COPY --from=builder /usr/src/app/target/x86_64-unknown-linux-musl/release/fat-rust /app/fat-rust

# Expose port
EXPOSE 3000

# Set environment variables
ENV RUST_LOG=info
ENV HOST=0.0.0.0
ENV PORT=3000

# Run as non-root user
WORKDIR /app
USER nonroot:nonroot

# Run the binary
ENTRYPOINT ["/app/fat-rust"]
