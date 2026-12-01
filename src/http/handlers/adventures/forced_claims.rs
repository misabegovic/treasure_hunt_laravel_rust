use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::claims;
use crate::http::handlers::adventures::claims::claimed;
use crate::http::handlers::adventures::location_checks::error;
use crate::models::{Adventure, User};

/// Lets an admin claim a player's current clue without being at the location.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    adventure: Adventure,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    if !user.admin {
        return Ok(error(StatusCode::UNAUTHORIZED, "Unauthorized. Admin access required."));
    }

    claimed(adventure.id, claims::claim(adventure.id, None, true).await?).await
}
