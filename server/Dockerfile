# Construire depuis la racine du dépôt (le serveur réutilise src-tauri/src) :
#   docker build -f server/Dockerfile -t crate-server .
FROM rust:1-slim AS build
WORKDIR /src
COPY src-tauri/src src-tauri/src
COPY server server
RUN cargo build --release --manifest-path server/Cargo.toml

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/server/target/release/crate-server /usr/local/bin/crate-server
ENV CRATE_DATA=/data CRATE_ADDR=0.0.0.0:8787
RUN mkdir /data && chown 1000 /data
VOLUME /data
EXPOSE 8787
USER 1000
CMD ["crate-server"]
