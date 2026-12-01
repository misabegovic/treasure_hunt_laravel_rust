# Laravel for Rust Application

TreasureHunt — a location-based treasure hunt platform for conferences, ported from the Rails app at https://github.com/Ruby-Austria/treasure_hunt to Laravel for Rust. Inertia v3 + React + TypeScript + Tailwind CSS v4 (Vite Plus) with server-side rendering, policies for authorization, live props over Reverb, PostgreSQL.

Read `docs/decisions.md` for what was ported, what changed versus Rails, and why.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (`HandleInertiaRequests` shares `auth`, `conference`, `status`; `require_admin`).
- `src/policies.rs` — `AdminPolicy`; model policies (`AdventurePolicy`, `HuntPolicy`) live in their model files.
- `src/actions/` — Game domain operations (location checks, claims, hints, team sync).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` — Broadcast events (`LeaderboardChanged`, `AdventureProgressed`, `TeamChanged`) that drive Inertia live props; channels are authorized in `src/routes/channels.rs`.
- `database/migrations/` — SQL migrations.
- `resources/views/app.html` — The Inertia root view.
- `resources/js/pages/` — Inertia React pages (`Admin/*` for the admin area); `layouts/`, `components/`, `lib/`, `types/` alongside.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Domain

- Gameplay is Inertia-native: forms post to resource handlers that redirect back with flash data (`check`, `notice`, `alert`, `credentials`, `import`) or validation errors; there is no JSON API besides `/api/stats`.

- **Hunt**: a route of clues. Only `approved` hunts with at least one clue are playable. Players see clues in id order.
- **Location**: a real place with coordinates and an unlock radius. A **Clue** links a hunt to a location with a riddle, hints and a fun fact.
- **Adventure**: one player's run of a hunt (`in_progress`, `completed`, `abandoned`), tracking solved clue ids, revealed hints and claim tokens. At most one per user and hunt is in progress.
- **Team**: players sharing progress. Claims propagate to teammates' in-progress adventures on the same hunt.
- Game rules live in `src/actions/` (`anti_cheat`, `location_check`, `claims`, `hints`, `leaderboard`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Run everything locally: `laravel dev` (server, queue worker, Vite) plus `laravel reverb:start` for live props
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Seed the Vienna example hunts: `cargo run -- db:seed rubyconf_austria`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
