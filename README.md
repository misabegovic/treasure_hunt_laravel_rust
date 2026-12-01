# Treasure Hunt — Laravel for Rust edition

A location-based treasure hunt platform for conferences, ported from the Rails app [Ruby-Austria/treasure_hunt](https://github.com/Ruby-Austria/treasure_hunt) to [Laravel for Rust](https://laravel.com/rust).

Players walk the city with their phones: each clue unlocks when they get close to the real location. Teams, hints on cooldowns, live leaderboards and a real-world treasure endgame.

> Work in progress: the port is being built in phases. See [`docs/decisions.md`](docs/decisions.md).

## Stack

- Rust ≥ 1.99, `laravel-rust` 0.1 (Axum + Tokio)
- PostgreSQL
- MiniJinja views + HTMX, Tailwind CSS v4 via Vite

## Development

```bash
cp .env.example .env          # set DATABASE_URL and APP_KEY
npm install && npm run build  # frontend assets
cargo run -- migrate          # create tables
cargo run                     # serve on http://127.0.0.1:8000
cargo test                    # test suite (needs a PostgreSQL user that can create databases)
```

With the [Laravel CLI](https://laravel.com/rust/docs/installation) installed, `laravel dev` runs the server, queue worker and Vite together, and `laravel <command>` replaces `cargo run -- <command>`.

## License

MIT. Originally built by Muhamed Isabegovic for RubyConf Austria 2026.
