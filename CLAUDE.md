@AGENTS.md

## Project notes

- Communicate with the user in their language; commit messages in English.
- This is a port of the Rails app in `Ruby-Austria/treasure_hunt`. When porting a feature, read the Rails source first and keep behavior identical unless `docs/decisions.md` records a deliberate change.
- Record every deliberate divergence from the Rails app in `docs/decisions.md`.
- Before committing: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
