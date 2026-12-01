use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{anti_cheat, location_check};
use crate::models::{Adventure, AdventurePolicy, Clue, Location, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CheckLocation {
    #[validate(required, between(-90.0, 90.0))]
    latitude: f64,
    #[validate(required, between(-180.0, 180.0))]
    longitude: f64,
    #[validate(min_value(0.0))]
    accuracy: Option<f64>,
}

/// Checks how close the player is to their clue. Within the unlock radius, the flashed result
/// carries a short-lived claim token for `claims::store`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut adventure: Adventure,
    Valid(input): Valid<CheckLocation>,
) -> laravel::Result<Redirect> {
    user.authorize(AdventurePolicy::play, &adventure).await?;

    let (lat, long) = (input.latitude, input.longitude);
    if let Err(message) = anti_cheat::check(&mut adventure, lat, long, input.accuracy).await? {
        invalid!(location => message);
    }

    let Some(location) = current_location(&adventure).await? else {
        invalid!(location => "No clue to solve");
    };

    let check = location_check::check(&mut adventure, &location, lat, long).await?;
    let mut result = json!({
        "can_claim": check.can_claim,
        "claim_token": check.claim_token,
        "temperature": check.temperature,
    });
    if user.admin {
        result["debug"] = json!({
            "distance": check.distance,
            "unlock_radius": check.unlock_radius,
            "user_location": { "lat": lat, "long": long },
            "clue_location": { "lat": location.lat, "long": location.long },
            "accuracy": input.accuracy,
        });
    }
    inertia::flash("check", result)?;

    Ok(Redirect::back())
}

async fn current_location(adventure: &Adventure) -> laravel::Result<Option<Location>> {
    let Some(clue_id) = adventure.current_clue_id.filter(|_| adventure.is_in_progress()) else {
        return Ok(None);
    };
    let Some(clue) = Clue::find(clue_id).await? else {
        return Ok(None);
    };

    Location::find(clue.location_id).await
}
