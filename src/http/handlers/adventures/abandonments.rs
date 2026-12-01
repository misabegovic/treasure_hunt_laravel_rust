use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::adventures::{self, authorize};
use crate::http::handlers::hunts;
use crate::models::{Adventure, AdventureStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut adventure: Adventure) -> laravel::Result<Redirect> {
    authorize(&user, &adventure)?;

    if !adventure.is_in_progress() {
        return Ok(
            redirect!(adventures::show, &adventure).with("alert", "Only in-progress adventures can be abandoned.")
        );
    }

    update!(adventure {
        status: AdventureStatus::Abandoned,
        current_clue_id: None::<i64>
    })
    .await?;

    Ok(redirect!(hunts::show, adventure.hunt_id)
        .with("notice", "Adventure abandoned.")
        .status(303))
}
