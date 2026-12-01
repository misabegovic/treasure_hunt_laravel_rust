# Decisions

Port of [Ruby-Austria/treasure_hunt](https://github.com/Ruby-Austria/treasure_hunt) (Rails 8.1) to [Laravel for Rust](https://laravel.com/rust) 0.1.

Records what was decided for the port and why, especially every place where this app deliberately differs from the Rails original.

## D-001: Stack (2026-12-01)

- **Framework:** `laravel-rust` 0.1 (beta) on Rust ≥ 1.99. Pre-1.0 releases may break APIs, so the crate stays pinned to `0.1` until an upgrade is planned.
- **Frontend:** server-rendered MiniJinja views + HTMX + small vanilla JS modules, Tailwind CSS v4 via Vite. This is the closest match to the Rails app's Hotwire (Turbo + Stimulus) approach. The skeleton's Inertia/React stack and the `inertia` Cargo feature are removed (`default-features = false`, features `database-postgres` and `minijinja`).
- **Database:** PostgreSQL, same as the Rails app.
- **Feature scope:** full parity with the Rails app, built in phases: foundation and models → player flow → teams, leaderboard and endgame → admin → PWA, seeds and deploy.

## D-002: Data model differences from Rails (2026-12-01)

The schema is a fresh design, not data-compatible with the Rails database:

- **Enums are text columns** (serde snake_case names such as `in_progress`), not Rails integer enums. This is Laravel for Rust's native enum mapping and keeps the database readable.
- **Coordinates are `double precision` (`f64`)** instead of `decimal(15,12)`. Haversine math runs in `f64` anyway, and double precision has more than enough accuracy for GPS (~1e-15 relative).
- **Tags are a `jsonb` string array** on `hunts` and `locations` instead of the polymorphic `acts-as-taggable-on` tables. Tags are only displayed and edited as a comma-separated list, so a join table adds nothing.
- **Dropped dead columns** left over from removed Rails features (AI generation, Google Places, payments): `ai_generated`, `generation_metadata`, `persona`, `price`, `google_place_id`, `metadata`, `reasoning` on hunts, and the whole `target_queues` table.
