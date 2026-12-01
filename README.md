# Treasure Hunt — Laravel for Rust edition

A location-based treasure hunt platform for conferences, written in [Laravel for Rust](https://laravel.com/rust). It's a full port of the Rails app [Ruby-Austria/treasure_hunt](https://github.com/Ruby-Austria/treasure_hunt), which ran at [RubyConf Austria 2026](https://rubyconf.at), where attendees explored Vienna solving GPS-verified clues.

Players walk the city with their phones, and each clue unlocks when they get close to the real location. There are teams, hints on a cooldown, live leaderboards and a real-world treasure endgame, all in an installable progressive web app that keeps working on shaky venue WiFi.

## For conference organizers

1. **Configure.** Rebrand with environment variables, no code edits needed:

   | Variable | Default |
   | --- | --- |
   | `CONFERENCE_NAME` | `RubyConf Austria 2026` |
   | `CONFERENCE_SHORT_NAME` | `RubyConf Treasure Hunt` (PWA name) |
   | `CONFERENCE_CITY` | `Vienna` |
   | `CONFERENCE_DATES` | `May 29–31, 2026` |
   | `CONFERENCE_THEME_COLOR` | `#e30818` |
   | `CONFERENCE_LOGO` | `/images/rubyconf_logo.svg` (any file under `public/`; empty shows the short name) |
   | `CONFERENCE_WEBSITE_URL` | `https://rubyconf.at` |
   | `CONFERENCE_CONTACT_EMAIL` | `info@rubyconf.at` |

2. **Create your hunts.** Deploy, log in as admin, and build hunts, locations and clues in the admin UI at `/admin`. Register attendees one by one or paste a list of emails. Each attendee gets a generated password.
3. **Learn from a real example.** [`examples/rubyconf-austria/hunts.json`](examples/rubyconf-austria/hunts.json) holds the two hunts that ran in Vienna: 39 stops across the city, with hand-validated coordinates and radii and hints tuned over weeks of playtesting. Load them with:
   ```bash
   cargo run -- db:seed rubyconf_austria
   ```
   The working notes behind those hunts, including the hint policy (never name the place in a hint) and how radii were tuned per landmark, live in the Rails repository under [`db/data/`](https://github.com/Ruby-Austria/treasure_hunt/tree/main/db/data).
4. **Deploy.** The app is a single binary plus `public/` and `resources/views/`:
   - **Docker Compose**: `APP_KEY=base64:... docker compose up --build` runs the app (with SSR), the queue worker, a Reverb WebSocket server and PostgreSQL. It migrates on start.
   - **Railway**: `railway.toml` is included. Create a project from this repo, add a PostgreSQL plugin, set `APP_KEY`, and add services for `queue:work` and `reverb:start`, or use managed Reverb.

   A conference's traffic is a few hundred phones, so a small box is plenty.

## Features

- **GPS treasure hunts**: clues are solved in order, and each is verified by proximity with short-lived claim tokens and anti-cheat checks (GPS accuracy, check rate).
- **Temperature feedback**: cold, closer, warm and hot hints on distance.
- **Hints**: revealed at random, one every 30 minutes.
- **Team play**: invite codes, shared progress, and joining merges your progress with the crew's.
- **Live leaderboard**: per-hunt rankings that update in real time, with your own position always visible. Teammates' claims move your adventure on live.
- **Treasure endgame**: solving every clue reveals the treasure location, access code and photo, watermarked with the player's email.
- **Admin UI**: hunts, clues, locations, attendees (bulk import), teams, treasure claims.
- **Installable PWA**: a web app manifest, a service worker and an offline page.

## Stack

- Rust ≥ 1.99, [`laravel-rust`](https://crates.io/crates/laravel-rust) 0.1 (Axum + Tokio)
- PostgreSQL
- Inertia v3 + React + TypeScript, Tailwind CSS v4 via Vite Plus, server-side rendering
- Live leaderboard and team progress over WebSockets (Reverb)

How the port maps onto the Rails app, and every deliberate difference, is recorded in [`docs/decisions.md`](docs/decisions.md).

## Development

```bash
cp .env.example .env            # set DATABASE_URL
cargo run -- key:generate       # writes APP_KEY to .env
npm install
cargo run -- migrate --seed     # tables + the admin user
cargo run -- db:seed rubyconf_austria   # optional: the Vienna example hunts
npm run dev                     # server + queue worker + Vite on http://127.0.0.1:8000
cargo run -- reverb:start       # in another terminal: WebSockets for the live leaderboard
cargo test                      # the test suite (the database user must be able to create databases)
npm run types:check && npm run check    # frontend typecheck, lint and format
```

The default admin login after seeding is `admin@treasurehunt.io` / `admin123456`. Override it with `ADMIN_PASSWORD`, and change it immediately in production.

With the [Laravel CLI](https://laravel.com/rust/docs/installation) installed, `laravel dev` runs the server, queue worker and Vite together, and `laravel <command>` replaces `cargo run -- <command>`.

## License

[MIT](LICENSE). Originally built by [Muhamed Isabegovic](https://muhamed.at) for RubyConf Austria 2026.
