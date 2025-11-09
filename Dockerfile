# Multi-stage build for production deployment
FROM rust:1.91.0-alpine3.22 AS builder

# Install build dependencies
RUN apk add --no-cache musl-dev

# Add musl target for static linking
RUN rustup target add x86_64-unknown-linux-musl

WORKDIR /usr/src/app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build for release with static linking
ENV RUSTFLAGS="-C target-feature=+crt-static"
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
