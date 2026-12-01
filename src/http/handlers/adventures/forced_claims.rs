use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::claims;
use crate::http::handlers::adventures::claims::claimed;
use crate::models::{Adventure, AdventurePolicy, User};

/// Lets an admin claim a player's current clue without being at the location.
pub async fn store(Authenticated(user): Authenticated<User>, adventure: Adventure) -> laravel::Result<Redirect> {
    user.authorize(AdventurePolicy::force_claim, &adventure).await?;

    if let Err(message) = claims::claim(adventure.id, None, true).await? {
        invalid!(claim_token => message);
    }

    claimed(adventure.id).await
}
