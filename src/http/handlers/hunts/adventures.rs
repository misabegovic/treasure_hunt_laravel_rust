use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::{adventures, hunts};
use crate::models::{Adventure, Hunt, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let hunt = Hunt::query()
        .filter(Hunt::id.eq(id) & Hunt::is_approved())
        .first_or_fail()
        .await?;

    let clue_ids = hunt.clue_ids().await?;
    let Some(first_clue_id) = clue_ids.first().copied() else {
        return Ok(redirect!(hunts::show, hunt.id).with("alert", "This hunt has no clues yet and cannot be started."));
    };

    let existing = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id) & Adventure::is_active())
        .first()
        .await?;
    if let Some(existing) = existing {
        return Ok(redirect!(adventures::show, &existing)
            .with("notice", "You already have an active adventure for this hunt!"));
    }

    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: first_clue_id
    })
    .await?;

    Ok(redirect!(adventures::show, &adventure).with("notice", "Adventure started! Good luck!"))
}
