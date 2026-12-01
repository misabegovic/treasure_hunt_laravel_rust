# syntax=docker/dockerfile:1
# Production image: the web server (with Inertia SSR), the queue worker, and the Reverb server all
# run from this one image with different commands. See docker-compose.yml for a complete setup.

FROM docker.io/library/node:24-bookworm-slim AS assets
WORKDIR /app
# The browser connects to Reverb with these, so they're baked into the JavaScript bundle...
ARG VITE_REVERB_APP_KEY=""
ARG VITE_REVERB_HOST=""
ARG VITE_REVERB_PORT="443"
ARG VITE_REVERB_SCHEME="https"
ENV VITE_REVERB_APP_KEY=$VITE_REVERB_APP_KEY VITE_REVERB_HOST=$VITE_REVERB_HOST \
    VITE_REVERB_PORT=$VITE_REVERB_PORT VITE_REVERB_SCHEME=$VITE_REVERB_SCHEME
COPY package.json package-lock.json vite.config.ts tsconfig.json ./
RUN npm ci
COPY resources ./resources
RUN npm run build:ssr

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

# Node stays in the runtime image for the SSR server...
FROM docker.io/library/node:24-bookworm-slim
RUN apt-get update -qq \
    && apt-get install --no-install-recommends -y ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /usr/local/bin/treasure-hunt ./treasure-hunt
COPY --from=assets /app/public/build ./public/build
COPY --from=assets /app/bootstrap/ssr ./bootstrap/ssr
COPY --from=assets /app/node_modules ./node_modules
COPY package.json ./
COPY public ./public
COPY resources/views ./resources/views
COPY bin/docker-entrypoint ./bin/docker-entrypoint
RUN mkdir -p storage/app/private storage/app/public storage/logs && chown -R node:node storage
USER node

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    INERTIA_SSR=true \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=database

EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s CMD curl -fsS http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["./bin/docker-entrypoint"]
CMD ["./treasure-hunt"]
