use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{anti_cheat, location_check};
use crate::http::handlers::adventures::authorize;
use crate::models::{Adventure, Clue, Location, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CheckLocation {
    latitude: Option<f64>,
    longitude: Option<f64>,
    accuracy: Option<f64>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut adventure: Adventure,
    Valid(input): Valid<CheckLocation>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    authorize(&user, &adventure)?;

    let (Some(lat), Some(long)) = (input.latitude, input.longitude) else {
        return Ok(error(StatusCode::BAD_REQUEST, "Latitude and longitude are required"));
    };

    if let Err(message) = anti_cheat::check(&mut adventure, lat, long, input.accuracy).await? {
        return Ok(error(StatusCode::FORBIDDEN, &message));
    }

    let Some(location) = current_location(&adventure).await? else {
        return Ok(error(StatusCode::BAD_REQUEST, "No clue to solve"));
    };

    let check = location_check::check(&mut adventure, &location, lat, long).await?;

    let mut response = json!({
        "can_claim": check.can_claim,
        "claim_token": check.claim_token,
        "temperature": check.temperature,
    });
    if user.admin {
        response["distance"] = json!(check.distance);
        response["unlock_radius"] = json!(check.unlock_radius);
        response["user_location"] = json!({ "lat": lat, "long": long });
        response["clue_location"] = json!({ "lat": location.lat, "long": location.long });
        response["user_accuracy"] = json!(input.accuracy.unwrap_or_default());
    }

    Ok((StatusCode::OK, Json(response)))
}

async fn current_location(adventure: &Adventure) -> laravel::Result<Option<Location>> {
    let Some(clue_id) = adventure.current_clue_id else {
        return Ok(None);
    };
    let Some(clue) = Clue::find(clue_id).await? else {
        return Ok(None);
    };

    Location::find(clue.location_id).await
}

pub(super) fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}
