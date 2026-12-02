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

## Benchmarks: three implementations compared

The same treasure hunt exists three times: the original [Rails app](https://github.com/Ruby-Austria/treasure_hunt) and its ports to [Laravel for Rust](https://github.com/misabegovic/treasure_hunt_laravel_rust) and to [Carlos / Rastrillo in Go](https://github.com/misabegovic/treasure_hunt_carlosframework). This section is the same in all three READMEs. It was measured on 2 December 2026, at Rails `37d632e`, Laravel for Rust `592b1f9` and Carlos `fad118e`.

### How it was measured

- **One machine:** 4 vCPUs, 16 GB RAM, Linux. The load generator ([hey](https://github.com/rakyll/hey)) shared those cores. Absolute numbers would be higher on dedicated hardware; compare the ratios.
- **Each app ran as its production setup ships it,** on its own database, seeded with the Vienna example hunts and the admin user:
  - **Rails:** Ruby 4.0.10 with YJIT and jemalloc, Thruster in front of Puma (one process, three threads, the shipped defaults), Solid Queue inside Puma, PostgreSQL 16.
  - **Laravel for Rust:** the release binary with the Inertia SSR server (Node) beside it, plus the queue worker and Reverb, PostgreSQL 16.
  - **Carlos:** the release binary, with SQLite inside the process.
- **The same screens in each app,** signed in as the admin with one adventure in progress. Each run lasted 10 s after a 2 s warm-up. Every request in every run answered 200.

### Server performance

Median latency with one client (ms) / throughput with 50 concurrent clients (requests/s):

| Screen | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Landing | 3.4 / 325 | 2.2 / 1,733 | 0.5 / 5,957 |
| Sign-in | 2.4 / 541 | 1.8 / 2,602 | 0.3 / 18,584 |
| Dashboard | 8.1 / 136 | 2.8 / 1,281 | 1.1 / 2,538 |
| Hunt brief | 5.3 / 177 | 2.8 / 1,301 | 1.0 / 2,412 |
| Adventure | 7.7 / 168 | 3.7 / 1,003 | 0.9 / 3,019 |
| Leaderboard | 5.4 / 191 | 3.1 / 1,199 | 1.2 / 1,520 |
| Admin dashboard | 5.5 / 197 | 3.7 / 1,033 | 0.9 / 2,621 |

| With 50 concurrent clients | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| p99 latency across the screens | 120–560 ms | 52–111 ms | 15–70 ms |
| Server CPU time per request | 2.5–8.1 ms | 0.8–2.3 ms | 0.1–1.7 ms |

A successful location check is the game's main action. It took a median of 11.8 ms in Rails (a JSON answer), 5.6 ms in Laravel for Rust and 2.0 ms in Carlos (12 checks each, spaced past the 3 s anti-cheat window). Both ports redirect back afterwards, so the browser then loads the page.

### Resources and operations

| | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Memory after load, all app processes (PSS) | 427 MB: web 178, Solid Queue 249 | 205 MB: web 53, SSR 87, queue 34, Reverb 32 | 131 MB in one process (76 MB idle) |
| Separate database server | PostgreSQL | PostgreSQL | none (a SQLite file) |
| Cold boot to the first 200 | 1.5 s | 35 ms, plus 0.2 s for the SSR server and 29 ms to migrate | 140 ms, migrations included |
| Docker image, on disk / compressed | 919 MB / 246 MB | 912 MB / 220 MB | 41 MB / 10.7 MB |
| Docker build from scratch | 70 s | 254 s | 33 s |
| Production dependencies | 101 gems, 5 importmap pins | 415 crates, 66 npm packages (257 with dev tools) | 30 Go modules |

### Frontend

Weight of a first visit with an empty cache, in kB over the network:

| | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Landing / adventure / admin dashboard | 212 / 200 / 75 | 718 / 693 / 585 | 261 / 266 / 132 |
| JavaScript on a player screen | 57 | about 460 | 7–12 (37 on the live leaderboard) |
| CSS / fonts | 17 / 114 | 68 / 121 | 72 / 159 |
| Compressed responses | yes (Thruster) | no | the framework's files only |

Lighthouse 12, median of three runs. Each cell shows the performance score, then the Largest Contentful Paint time:

| | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Desktop: landing / adventure | 99 / 99 · 0.74–0.77 s | 97 / 97 · 1.0 s | 100 / 100 · 0.60–0.68 s |
| Mobile, throttled: landing / adventure | 93 / 91 · 2.8 s | 69 / 69 · 4.9–5.2 s | 94 / 91 · 2.9–3.0 s |
| Accessibility · best practices | 96 · 100 | 96–100 · 100 | 96–100 · 100 |

### Codebase and tests

Lines of code counted with [scc](https://github.com/boyter/scc), without docs, generated files or vendored files:

| | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Server code | 1.3k Ruby (app, config, lib) | 3.1k Rust | 4.6k Go |
| Views and frontend | 2.5k ERB, 0.5k JS | 4.1k TypeScript (React) | 0.9k templates, 1.2k CSS, 0.1k JS |
| Migrations | 3.7k Ruby (83 migration and schema files) | 0.2k | 0.1k |
| Tests | 4.2k lines: 419 tests + 9 system tests | 2.1k lines: 116 tests | 2.2k lines: 81 tests + perf and browser tests |
| Test suite run | 10.6 s, plus 8.9 s for the system tests | 3 s | 2.5 s |
| Full CI gate, cold / warm cache | 28 s (lint, audits, tests; no compiling), plus 15 s for the system tests | 115 s / 8 s | 156 s / 20 s (`make ci`) |
| Rebuild after a one-line change | not needed | 3.7 s debug, 40 s release | 0.4–1.5 s |

### Feature parity

The game rules are the same in all three: a 150 m GPS accuracy limit, 3 s between checks, 2-minute claim tokens, a 30-minute hint cooldown, a 50 m default unlock radius, shared team progress, and the treasure photo watermarked with the player's email. The main differences:

| | Rails | Laravel for Rust | Carlos |
|---|---|---|---|
| Frontend | Hotwire (Turbo + Stimulus), Tailwind | Inertia + React + TypeScript with SSR, Tailwind | Server-rendered templates that work without JavaScript (except sign-in's proof of work) |
| Gameplay requests | JSON endpoints | Inertia form posts, no JSON API | HTML form posts |
| Live leaderboard | No, the page refreshes | Yes, over WebSockets (Reverb) | Yes, pushed from the app process |
| Background processes | Solid Queue | Queue worker and Reverb | None |
| Destructive actions | Confirmation modals | Confirmation modals | A confirmation page each |

Both ports dropped the unused hunt price and made the estimated duration and each clue's title and riddle editable. Each port's `docs/decisions.md` lists every deliberate difference from Rails.

### Caveats and known gaps

- **Rails** runs one Puma process, the shipped default, so it uses about one core. Setting `WEB_CONCURRENCY` to the core count would raise its throughput, at the cost of memory.
- **Laravel for Rust** serves its HTML, JavaScript and CSS uncompressed: its JavaScript is 536 kB raw and 155 kB gzipped. This is most of its gap on mobile. Its image also carries all of `node_modules` (349 MB, dev tools included) and an unstripped 58 MB binary.
- **Carlos** compresses only the framework's own files. Its `app.css` (69 kB, 13 kB gzipped) and its HTML go out uncompressed, and its self-hosted fonts are served with `Cache-Control: no-cache`. On CARLOS the platform's edge may compress responses; these numbers come from the binary directly. The repository has no CI workflow yet, so `make ci` runs only locally.
- Rails' system tests broke on current Chrome: Capybara 3.40 resets the browser with a `*` origin that Chrome now rejects. `test/application_system_test_case.rb` works around it, and the timings above were taken with that fix.
- Docker build times include pulling the base images. The Rust and Go timings start from an empty build cache.

## License

[MIT](LICENSE). Originally built by [Muhamed Isabegovic](https://muhamed.at) for RubyConf Austria 2026.
