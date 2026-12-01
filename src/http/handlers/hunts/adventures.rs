use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::events::LeaderboardChanged;
use crate::http::handlers::{adventures, hunts};
use crate::models::{Adventure, Hunt, HuntPolicy, User};

/// Starts the hunt on its first clue, or resumes the player's adventure already in progress.
pub async fn store(Authenticated(user): Authenticated<User>, hunt: Hunt) -> laravel::Result<Redirect> {
    user.authorize(HuntPolicy::start, &hunt).await?;

    let Some(first_clue_id) = hunt.clue_ids().await?.first().copied() else {
        inertia::flash("alert", "This hunt has no clues yet and cannot be started.")?;
        return Ok(redirect!(hunts::show, &hunt));
    };

    let existing = user
        .adventures()
        .filter(Adventure::hunt_id.eq(hunt.id) & Adventure::is_active())
        .first()
        .await?;
    if let Some(existing) = existing {
        inertia::flash("notice", "You already have an active adventure for this hunt!")?;
        return Ok(redirect!(adventures::show, &existing));
    }

    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: first_clue_id
    })
    .await?;
    LeaderboardChanged { hunt_id: Some(hunt.id) }.dispatch().await?;
    inertia::flash("notice", "Adventure started! Good luck!")?;

    Ok(redirect!(adventures::show, &adventure))
}
