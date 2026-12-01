use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::claims;
use crate::models::{Adventure, AdventurePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ClaimClue {
    #[validate(required)]
    claim_token: String,
}

/// Claims the current clue with the token from a successful location check.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    adventure: Adventure,
    Valid(input): Valid<ClaimClue>,
) -> laravel::Result<Redirect> {
    user.authorize(AdventurePolicy::play, &adventure).await?;

    if let Err(message) = claims::claim(adventure.id, Some(&input.claim_token), false).await? {
        invalid!(claim_token => message);
    }

    claimed(adventure.id).await
}

/// Flashes the result of a successful claim and returns to the adventure.
pub(super) async fn claimed(adventure_id: i64) -> laravel::Result<Redirect> {
    let adventure = Adventure::find_or_fail(adventure_id).await?;
    let message = if adventure.all_clues_solved().await? {
        "Route cleared!"
    } else {
        "Clue claimed!"
    };
    inertia::flash("notice", message)?;

    Ok(Redirect::back())
}
