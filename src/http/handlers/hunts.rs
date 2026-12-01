pub mod adventures;
pub mod treasure_image;

use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::progress::Progress;
use crate::models::{Adventure, AdventureStatus, Hunt, HuntPolicy, User};

const PAST_PER_PAGE: u64 = 5;

#[laravel::query]
pub struct ShowQuery {
    #[default = 1]
    #[validate(min_value(1))]
    past_page: u64,
}

#[derive(Serialize)]
struct PastAdventure {
    id: i64,
    solved: usize,
    hints_used: i32,
    finished_at: Timestamp,
}

pub async fn show(auth: Auth<User>, hunt: Hunt, Query(query): Query<ShowQuery>) -> laravel::Result<Page> {
    auth.authorize(HuntPolicy::view, &hunt).await?;
    head::merge(
        Head::new()
            .title(&hunt.name)
            .description(hunt.description.clone().unwrap_or_default()),
    );

    let total = Hunt::query()
        .with_count(Hunt::clues)
        .find_or_fail(hunt.id)
        .await?
        .clues
        .count();

    let Some(user) = auth.user().await? else {
        return Ok(inertia::render(
            "Hunts/Show",
            props! { hunt, progress => Progress::new(0, total), adventure_id => None::<i64> },
        ));
    };

    let adventure = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id) & Adventure::is_active())
        .order_by(Adventure::created_at.desc())
        .first()
        .await?;
    let progress = Progress::new(adventure.as_ref().map_or(0, Adventure::solved_count), total);

    let finished = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id) & Adventure::status.eq(AdventureStatus::Completed));
    let count = finished.clone().count().await?;
    let pages = count.div_ceil(PAST_PER_PAGE);
    let page = query.past_page.min(pages.max(1));
    let past: Vec<PastAdventure> = finished
        .order_by(Adventure::created_at.desc())
        .offset((page - 1) * PAST_PER_PAGE)
        .limit(PAST_PER_PAGE)
        .get()
        .await?
        .into_iter()
        .map(|adventure| PastAdventure {
            id: adventure.id,
            solved: adventure.solved_count(),
            hints_used: adventure.hints_used,
            finished_at: adventure.updated_at,
        })
        .collect();

    Ok(inertia::render(
        "Hunts/Show",
        props! {
            hunt,
            progress,
            adventure_id => adventure.map(|adventure| adventure.id),
            past => serde_json::json!({
                "data": past,
                "count": count,
                "page": page,
                "pages": pages,
                "from": (page - 1) * PAST_PER_PAGE + 1,
                "to": (page * PAST_PER_PAGE).min(count),
            }),
        },
    ))
}
