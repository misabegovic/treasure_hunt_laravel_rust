# syntax=docker/dockerfile:1
# Production image: build with `docker build -t treasure-hunt .` and run with
#   docker run -p 8000:8000 -e APP_KEY=base64:... -e DATABASE_URL=postgres://... treasure-hunt
# The entrypoint runs pending migrations before starting the server (set RUN_MIGRATIONS=false to skip).

FROM docker.io/library/node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json vite.config.ts ./
RUN npm ci
COPY resources ./resources
RUN npm run build

FROM docker.io/library/rust:1-slim-bookworm AS build
WORKDIR /app
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY examples ./examples
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/treasure-hunt /usr/local/bin/treasure-hunt

FROM docker.io/library/debian:bookworm-slim
RUN apt-get update -qq \
    && apt-get install --no-install-recommends -y ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1000 app
WORKDIR /app
COPY --from=build /usr/local/bin/treasure-hunt ./treasure-hunt
COPY --from=assets /app/public/build ./public/build
COPY public ./public
COPY resources/views ./resources/views
COPY bin/docker-entrypoint ./bin/docker-entrypoint
RUN mkdir -p storage/app/private storage/app/public storage/logs && chown -R app:app storage
USER app

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=database

EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s CMD curl -fsS http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["./bin/docker-entrypoint"]
CMD ["./treasure-hunt"]
