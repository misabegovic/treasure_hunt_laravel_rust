use laravel::auth::Auth;
use laravel::config::Section;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::conference::Conference;
use crate::http::handlers::dashboard;
use crate::models::{Hunt, User};

#[derive(Serialize)]
struct HuntSummary {
    id: i64,
    name: String,
    clues: u64,
}

/// The public landing page; signed-in players go straight to their dashboard.
pub async fn index(auth: Auth<User>, conference: Section<Conference>) -> laravel::Result<Response> {
    if auth.check().await? {
        return Ok(redirect!(dashboard::show).into_response());
    }

    head::merge(Head::new().exact_title(format!("{} — Treasure Hunt", conference.name)));

    let hunts: Vec<HuntSummary> = Hunt::query()
        .filter(Hunt::is_approved())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await?
        .into_iter()
        .map(|hunt| HuntSummary {
            id: hunt.id,
            clues: hunt.clues.count(),
            name: hunt.name,
        })
        .collect();

    Ok(inertia::render("Welcome", props! { hunts }).into_response())
}
