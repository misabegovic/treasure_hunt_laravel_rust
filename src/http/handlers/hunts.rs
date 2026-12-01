pub mod adventures;
pub mod treasure_images;

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::progress::Progress;
use crate::models::{Adventure, AdventureStatus, Hunt, User};

const PAST_PER_PAGE: u64 = 5;

#[laravel::query]
pub struct ShowQuery {
    past_page: Option<i64>,
}

pub async fn show(
    auth: Auth<User>,
    Params(id): Params<i64>,
    Query(query): Query<ShowQuery>,
) -> laravel::Result<Response> {
    let Some(hunt) = Hunt::query()
        .filter(Hunt::id.eq(id) & Hunt::is_approved())
        .with_count(Hunt::clues)
        .first()
        .await?
    else {
        return Ok(Redirect::to("/")
            .with("alert", "Hunt not found or not available.")
            .into_response());
    };
    let total = hunt.clues.count();

    let Some(user) = auth.user().await? else {
        let progress = Progress::new(0, total);
        return Ok(view(
            "hunts.show",
            data! { hunt, progress, latest_adventure => None::<Adventure> },
        )
        .into_response());
    };

    let latest_adventure = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id) & Adventure::is_active())
        .order_by(Adventure::created_at.desc())
        .first()
        .await?;
    let progress = Progress::new(latest_adventure.as_ref().map_or(0, Adventure::solved_count), total);

    let past = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id))
        .filter(Adventure::status.eq(AdventureStatus::Completed));
    let past_count = past.clone().count().await?;
    let past_total_pages = past_count.div_ceil(PAST_PER_PAGE);
    let past_page = query.past_page.unwrap_or(1).max(1) as u64;
    let past_adventures = past
        .order_by(Adventure::created_at.desc())
        .offset((past_page - 1) * PAST_PER_PAGE)
        .limit(PAST_PER_PAGE)
        .get()
        .await?;
    let past_from = (past_page - 1) * PAST_PER_PAGE + 1;
    let past_to = (past_page * PAST_PER_PAGE).min(past_count);

    Ok(view(
        "hunts.show",
        data! {
            hunt,
            progress,
            latest_adventure,
            past_adventures,
            past_count,
            past_page,
            past_total_pages,
            past_from,
            past_to,
        },
    )
    .into_response())
}
