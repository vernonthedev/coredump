# syntax=docker/dockerfile:1

# ---------- Frontend build ----------
FROM node:24-bookworm-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
RUN npm run build

# ---------- Rust build ----------
FROM rust:1.100-bookworm AS builder
WORKDIR /app
COPY . .
COPY --from=frontend /app/public/build ./public/build
RUN cargo build --release --locked

# ---------- Runtime ----------
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/coredump /usr/local/bin/coredump
COPY --from=frontend /app/public/build ./public/build
COPY public ./public
COPY resources ./resources
COPY storage ./storage
COPY docker-entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh \
    && mkdir -p storage/app/public \
    storage/framework/cache/data \
    storage/framework/sessions \
    storage/framework/views \
    storage/logs
ENV PORT=8080 \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]