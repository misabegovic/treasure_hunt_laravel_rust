use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::hints::{self, HintOutcome};
use crate::models::{Adventure, AdventurePolicy, User};

/// Reveals a random hint for the current clue, at most one every 30 minutes.
pub async fn store(Authenticated(user): Authenticated<User>, mut adventure: Adventure) -> laravel::Result<Redirect> {
    user.authorize(AdventurePolicy::play, &adventure).await?;

    match hints::reveal(&mut adventure).await? {
        HintOutcome::Revealed { .. } => inertia::flash("notice", "Hint revealed.")?,
        HintOutcome::AllRevealed => inertia::flash("notice", "All hints have been revealed")?,
        HintOutcome::CoolingDown { .. } => invalid!(hint => "Please wait before revealing another hint"),
        HintOutcome::Unavailable(message) => invalid!(hint => message),
    }

    Ok(Redirect::back())
}
