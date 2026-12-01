use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::admin::hunts;
use crate::models::Hunt;

/// Marks a hunt's real-world treasure as claimed, so finishers see it's already gone.
pub async fn store(mut hunt: Hunt) -> laravel::Result<Redirect> {
    let now: Timestamp = laravel::now().into();
    update!(hunt {
        treasure_claimed_at: now,
        treasure_claimed_by: "Admin"
    })
    .await?;
    inertia::flash("notice", "Treasure marked as claimed.")?;

    Ok(redirect!(hunts::show, &hunt))
}

/// Makes the treasure available again, for example after a mistaken claim.
pub async fn destroy(mut hunt: Hunt) -> laravel::Result<Redirect> {
    update!(hunt {
        treasure_claimed_at: None::<Timestamp>,
        treasure_claimed_by: None::<String>
    })
    .await?;
    inertia::flash("notice", "Treasure marked as available.")?;

    Ok(redirect!(hunts::show, &hunt))
}
