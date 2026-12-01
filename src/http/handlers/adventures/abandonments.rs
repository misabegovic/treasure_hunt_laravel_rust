use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::events::LeaderboardChanged;
use crate::http::handlers::{adventures, hunts};
use crate::models::{Adventure, AdventurePolicy, AdventureStatus, Hunt, User};

/// Gives up on an adventure in progress; the player may start the hunt again later.
pub async fn store(Authenticated(user): Authenticated<User>, mut adventure: Adventure) -> laravel::Result<Redirect> {
    user.authorize(AdventurePolicy::play, &adventure).await?;

    if !adventure.is_in_progress() {
        inertia::flash("alert", "Only in-progress adventures can be abandoned.")?;
        return Ok(redirect!(adventures::show, &adventure));
    }

    update!(adventure {
        status: AdventureStatus::Abandoned,
        current_clue_id: None::<i64>
    })
    .await?;
    LeaderboardChanged {
        hunt_id: Some(adventure.hunt_id),
    }
    .dispatch()
    .await?;
    inertia::flash("notice", "Adventure abandoned.")?;

    let hunt = Hunt::find_or_fail(adventure.hunt_id).await?;
    Ok(redirect!(hunts::show, &hunt))
}
