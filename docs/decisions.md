# Decisions

Port of [Ruby-Austria/treasure_hunt](https://github.com/Ruby-Austria/treasure_hunt) (Rails 8.1) to [Laravel for Rust](https://laravel.com/rust) 0.1.

Records what was decided for the port and why, especially every place where this app deliberately differs from the Rails original.

## D-001: Stack (2026-12-01)

> The frontend bullet is superseded by D-009: the app now uses Inertia + React.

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

## D-003: Authentication (2026-12-01)

- Session login with the framework's `Auth<User>` guard. Emails are lowercased before lookup, matching the Rails `find_by(email: params[:email]&.downcase)`.
- A failed login **redirects back to `/login` with an `alert` flash** instead of re-rendering with `422`. That's the idiomatic flow for MiniJinja forms, and the user sees the same message.
- Login throttling keeps the Rails limit, 10 attempts per 3 minutes per IP, counting every attempt, using `laravel::rate_limit`. Throttled attempts redirect to the login page with the same alert.
- Flash messages keep the Rails `notice` and `alert` keys and render as toasts.
- Conference branding moves from `config/conference.yml` to `CONFERENCE_*` environment variables (`src/config/conference.rs`), with the RubyConf Austria values as defaults.

## D-004: Player flow (2026-12-01)

> The URL, JSON-endpoint and vanilla-JS bullets are superseded by D-009. The game rules still hold.

- **URLs match the Rails app** (`/hunts/{id}`, `POST /hunts/{id}/adventures`, `/adventures/{id}/check_location`, `claim_clue`, `force_claim`, `increment_hint_usage`, `DELETE /adventures/{id}/abandon`) so links, bookmarks and the PWA cache keep working. Following the framework's conventions, each non-CRUD operation lives in its own sub-resource handler module (`adventures::location_checks`, `claims`, `forced_claims`, `hints`, `abandonments`).
- **Rails services became plain async functions** in `src/actions/` (`anti_cheat`, `location_check`, `claims`, `hints`, `leaderboard`) with the same rules: 150 m accuracy limit, 3 s between checks, 2-minute claim tokens, a 30-minute hint cooldown, and team propagation on claim.
- **The JSON endpoints keep the Rails status codes and payloads** (400/403/401/429 with `{ "error": .. }`), so the ported JavaScript client behaves the same.
- **Location checks fall back to a 50 m radius** when a location has no `unlock_radius`, while `Location::is_within_radius` falls back to 200 m. Both mirror Rails exactly, inconsistency included.
- **Kept but unused, as in Rails:** `Location::record_player_claim` (the claim-learning average) and user flagging (`flagged_at`). Rails never calls the first and never sets the second. Admin can still unflag (Phase 4).
- **Adventure ownership:** another player's adventure answers `404`, like Rails' scoped `find`. Admins may open any adventure.
- **Stimulus controllers became small vanilla modules** (`resources/js/adventure.js`, `toasts.js`, `toggles.js`) wired through `data-*` attributes. Data reaches scripts through `tojson` in single-quoted attributes. MiniJinja's `js` filter emits a JavaScript expression, not JSON, so it can't be used there.

## D-005: Teams, leaderboard and stats (2026-12-01)

- **Team routes keep the Rails URLs** (`/team`, `/team/new`, `POST /team/join`, `DELETE /team/leave`, `POST /team/regenerate_code`), with handlers split into `teams`, `team_memberships` and `team_invite_codes`.
- **Membership is a `team_memberships` join table** (`Team::members`, a belongs-to-many), with a unique index on `user_id` so a user can belong to only one team. Team names are unique regardless of case, enforced by a `lower(name)` unique index and checked in the handler. PostgreSQL's `unique` validation rule compares text exactly.
- **Joining a team merges progress** with teammates' in-progress adventures on the same hunts (`actions::claims::sync_new_member`), and **claims propagate** to teammates, as in Rails. A team with a completed adventure is locked: nobody can leave it.
- **The leaderboard** ranks each team (or solo player) by its best adventure per hunt (most clues solved, earliest progress breaks ties), with five entries per page and independent `page_<hunt id>` parameters. The signed-in player's entry is pinned below the page when it isn't on it.
- **`/stats` and `/stats.json`** serve the same JSON, cached for five minutes with `cache::remember`. As in Rails, no page currently consumes it.
- Turbo's `data-turbo-confirm` and the inline clipboard script became `data-confirm` and `data-copy` attributes, handled in `resources/js/forms.js`.

## D-006: Admin (2026-12-01)

- **Admin routes live in `src/routes/admin.rs`**, mounted under `/admin` behind `Authenticate` and `require_admin`. Non-admins are redirected home with "You must be an admin to access this page.", as in Rails.
- **CRUD uses the framework's resource routes**, so the "new" form is `/admin/<resource>/create` rather than Rails' `/new`. Admin URLs aren't bookmarked by players, so this follows Laravel conventions instead of Rails.
- **Every form is a fill struct** (`#[laravel::input(fills = ..)]`), so admins can only write the columns each form declares. Comma-separated tags and hints are split by `support::split_list`.
- **Improvements over the Rails admin** (each a gap that made seeded content uneditable):
  - The clue form edits `title` and `riddle`, which players see but Rails couldn't edit.
  - The hunt form edits `estimated_duration_min`, shown on the hunt brief.
  - "Mark as available" undoes a treasure claim.
  - A duplicate clue for the same hunt and location is a form error, not a database error.
- **Treasure photos** (Rails Active Storage) are stored on the private `local` disk under `treasure-images/`. They're served by `GET /hunts/{id}/treasure_image` only to admins and to players whose team finished the hunt. Active Storage URLs were effectively public.
- **Attendees** get a 10-character random password, shown once in the flash (single add) or in the import results table (bulk import), as in Rails. Bulk import splits on newlines, commas and semicolons, drops duplicates, and reports invalid or taken addresses per line.

## D-007: PWA, error pages, example data and deploy (2026-12-01)

> The error-page and deploy bullets are updated by D-009.

- **PWA**: `/manifest` (and `/manifest.json`) is generated from the conference config. The network-first service worker is a static `public/service-worker.js`, served at `/service-worker.js` rather than Rails' `/service-worker`, and falls back to `public/offline.html`.
- **Error pages** are MiniJinja views (`resources/views/errors/404.html`, `419.html`, `4xx.html`, `5xx.html`). They keep the Rails copy and look, but are branded from the conference config instead of hard-coded. Rails' `422` "session expired" page maps to Laravel's `419` (CSRF mismatch).
- **The RubyConf Austria example** isn't re-typed by hand: the Rails `examples/rubyconf-austria/seeds.rb` was executed against in-memory stand-ins for the models and exported to `examples/rubyconf-austria/hunts.json` (2 hunts, 34 locations, 39 clues). The `rubyconf_austria` seeder loads it idempotently, matching hunts by name, locations by name and city, and clues by hunt and location. Seeding in file order keeps Rails' play order, since clues are played by id.
- **Deploy**: a multi-stage `Dockerfile` (Node for assets, Rust for the release binary, slim Debian runtime) whose entrypoint runs `migrate --force` before serving (Rails ran `db:prepare`). It also ships a `railway.toml`. The Rails Kamal config isn't ported: Kamal can deploy this image as-is.
- **Removed from the skeleton**: the Inertia/React frontend, the sample `inspire` command and its hourly schedule. The app has no scheduled work.

## D-008: Not ported (2026-12-01)

- **Rollbar error reporting.** Laravel for Rust logs every server failure through `tracing`. Hook up an error tracker with a tracing layer or `with_errors(|errors, _| errors.report_all(..))` when one is chosen.
- **`allow_browser versions: :modern`** (Rails' 406 page for old browsers). The app uses only widely supported browser APIs, and blocking browsers at a conference costs more than it saves.
- **The `stats_counter` Stimulus controller.** No Rails view used it. The `/stats` endpoint it polled is ported.
- **The landing page hunt count** is now live (`approved` hunts) instead of the hard-coded "02".

## D-009: Inertia + React, the Laravel for Rust way (2026-12-01)

The first port kept Rails' server-rendered approach (MiniJinja + HTMX). At the owner's request, the frontend and the HTTP layer were rebuilt the way a Laravel for Rust application is meant to be built:

- **Frontend: Inertia v3 + React + TypeScript + Tailwind CSS v4 on Vite Plus**, from the framework skeleton. Every page is a React component under `resources/js/pages/`, including the admin area (`Admin/*`). `resources/views/app.html` is the only template. Shared props (`auth.user`, `auth.team`, `conference`, `status`) come from `HandleInertiaRequests`, and history encryption is on, so the back button can't show private pages after logout.
- **Laravel resource routes instead of Rails URLs.** Gameplay actions are sub-resources: `POST /adventures/{id}/location-checks`, `/claims`, `/forced-claims`, `/hints` and `/abandonments`, plus `POST /hunts/{id}/adventures`. Team actions are single resources: `/team`, `/team/create`, `POST|DELETE /team/membership`, `PUT /team/invite-code`. Admin URLs use kebab-case (`/hunts/{id}/treasure-claim`, `DELETE /attendees/{id}/flag`). The stats endpoint moved to `/api/stats` and the manifest to `/manifest.webmanifest`.
- **Inertia-native gameplay, no JSON API.** A location check redirects back with its result (temperature and claim token) as Inertia flash data (`check`). Claims, hints and refusals (anti-cheat, an expired or invalid token, the hint cooldown) come back as validation errors on `location`, `claim_token` and `hint`. Admin-only debug details travel inside the same flash. Messages use `inertia::flash("notice" | "alert", ..)` and render as toasts.
- **Policies.** `AdventurePolicy` (view, play and force_claim, with a `before` hook that lets admins do everything) answers 404 for another player's adventure, as Rails' scoped find did. `HuntPolicy` (view, start, view_treasure) and `AdminPolicy` (access) guard the admin area. Non-admins now get a **403** in the admin area instead of Rails' redirect home with an alert, and unapproved hunts answer **404** instead of redirecting.
- **Live props over Reverb.** Claims, adventure starts and abandons, and team joins and leaves dispatch broadcast events through the queue. The leaderboard (`boards`) and the dashboard's explorers listen on the public `leaderboard` channel. An adventure's `play` prop listens on `private-adventures.{id}`, so a teammate's claim moves your screen on. The team page listens on `private-teams.{id}`. Private channels are authorized by the policies in `src/routes/channels.rs`. Without a Reverb key at build time, the client simply doesn't subscribe and pages work as before.
- **SSR.** `npm run build:ssr` builds `bootstrap/ssr/app.js`. With `INERTIA_SSR=true`, pages arrive fully rendered, and per-page titles and meta come from `laravel::head` (`with_head` defaults from the conference config, `head::merge` in handlers, `noindex` for the admin area and error pages).
- **Errors** render through the Inertia `Error` page. A form whose CSRF token expired goes back to its page with a `status` notice instead of showing a 419 page.
- **Bulk-import results** are flashed (`import`) and shown on the import page after a redirect, instead of a page rendered from the POST. A single attendee's generated password is flashed as `credentials`.
- **Deploy:** one image runs the web server (with the SSR server beside it), the queue worker that delivers broadcasts, and `reverb:start`. `docker-compose.yml` wires all of them to PostgreSQL. The framework describes `reverb:start` as a development server and recommends managed Reverb (Laravel Cloud) in production: point `BROADCAST_CONNECTION` and the `REVERB_*` / `VITE_REVERB_*` settings at it to switch.
