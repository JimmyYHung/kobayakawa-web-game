# Build stage
FROM rust:1.78-slim as builder

WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    sqlite3 \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo files (backend crate lives in ./backend)
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/migrations ./migrations

# Create dummy main.rs to cache dependencies
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Copy actual source
COPY backend/src ./src

# Build application
RUN cargo build --release

# Frontend build stage (Kobayakawa game frontend)
FROM node:20-alpine as frontend-builder

WORKDIR /app/frontend

COPY kobayakawa-web/frontend/package*.json ./
RUN npm ci

COPY kobayakawa-web/frontend/ ./
RUN npm run build

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    sqlite3 \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy backend binary
COPY --from=builder /app/target/release/kobayakawa-web /app/kobayakawa-web

# Copy frontend static files
COPY --from=frontend-builder /app/static ./static

# Copy migrations
COPY --from=builder /app/migrations ./migrations

# Create non-root user
RUN useradd -r -s /bin/false appuser && \
    mkdir -p /app/data && \
    chown -R appuser:appuser /app

USER appuser

# Expose port
EXPOSE 3000

# Environment variables
ENV APP_DATABASE__URL=sqlite:/app/data/kobayakawa.db
ENV APP_SERVER__HOST=0.0.0.0
ENV APP_SERVER__PORT=3000
ENV RUST_LOG=info

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3000/healthz || exit 1

# Run application
CMD ["/app/kobayakawa-web"]