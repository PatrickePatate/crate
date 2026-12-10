# Build from the repository root (the app reuses src-tauri/src):
#   docker build -f web/Dockerfile -t crate-web .
FROM node:24-slim AS assets
WORKDIR /app
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM rust:1-slim AS build
WORKDIR /src
COPY src-tauri/src src-tauri/src
COPY web web
RUN cargo build --release --manifest-path web/Cargo.toml

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates sqlite3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/web/target/release/web /usr/local/bin/crate
COPY --from=assets /app/public public
COPY web/resources/views resources/views
RUN mkdir -p storage/app storage/logs && chown -R 1000 storage
ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000 LOG_CHANNEL=stderr \
    DB_CONNECTION=sqlite DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc \
    SESSION_DRIVER=database CACHE_STORE=database QUEUE_CONNECTION=sync
VOLUME /app/storage
EXPOSE 8000
USER 1000
# schedule:run chaque minute (sauvegarde S3 quotidienne) en tâche de fond, le serveur reste le processus principal.
CMD ["sh", "-c", "crate migrate --force && { while true; do sleep $((60 - $(date +%S))); crate schedule:run; done & } && exec crate"]
