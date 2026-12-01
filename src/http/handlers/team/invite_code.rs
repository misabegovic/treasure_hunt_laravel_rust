use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::team;
use crate::models::{Team, User};

/// Replaces the team's invite code, so an old code that leaked no longer works.
pub async fn update(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(mut current) = user.team().await? else {
        return Ok(redirect!(team::create));
    };

    update!(current {
        invite_code: Team::generate_invite_code()
    })
    .await?;
    inertia::flash("notice", "New invite code generated.")?;

    Ok(redirect!(team::show))
}
