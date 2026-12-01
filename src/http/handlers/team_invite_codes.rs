use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::teams::not_in_team;
use crate::models::{Team, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(mut team) = user.team().await? else {
        return Ok(not_in_team());
    };

    update!(team {
        invite_code: Team::generate_invite_code()
    })
    .await?;

    Ok(Redirect::to("/team").with("notice", "New invite code generated."))
}
