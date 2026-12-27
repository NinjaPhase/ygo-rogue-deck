# syntax=docker/dockerfile:1
# The duel log server. Build from the repository root:
#   docker build -f telemetry/Dockerfile -t duel-telemetry .

# The dashboard.
FROM node:24-bookworm-slim AS web
WORKDIR /src/telemetry/web
COPY telemetry/web/package.json telemetry/web/package-lock.json ./
RUN npm ci
COPY assets/fonts /src/assets/fonts
COPY telemetry/web ./
RUN npm run build

FROM rust:1-bookworm AS build
WORKDIR /src
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY core ./core
COPY telemetry ./telemetry
COPY --from=web /src/telemetry/web/dist ./telemetry/web/dist
# The dashboard's names.
COPY assets/data/spirit ./assets/data/spirit
COPY assets/data/rogue ./assets/data/rogue
# The workspace lists the game too; only its manifest is needed to build
# the server.
COPY ui/Cargo.toml ./ui/Cargo.toml
RUN mkdir -p ui/src && echo 'fn main() {}' > ui/src/main.rs
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p duel_telemetry \
    && cp target/release/duel_telemetry /duel_telemetry

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --home /data duel && mkdir -p /data && chown duel /data
COPY --from=build /duel_telemetry /usr/local/bin/duel_telemetry
USER duel
ENV BIND=0.0.0.0:8080 DB_PATH=/data/duels.db
EXPOSE 8080
VOLUME /data
HEALTHCHECK --interval=30s --timeout=3s CMD ["/bin/sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/8080 && printf 'GET /healthz HTTP/1.0\\r\\n\\r\\n' >&3 && grep -q ok <&3"]
CMD ["duel_telemetry"]
