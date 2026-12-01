use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::claims;
use crate::http::handlers::teams::not_in_team;
use crate::models::{Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct JoinTeam {
    #[transform(uppercase)]
    invite_code: Option<String>,
}

/// Joins a team by invite code, merging the new member's progress with the crew's.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<JoinTeam>,
) -> laravel::Result<Redirect> {
    if user.team().await?.is_some() {
        return Ok(Redirect::to("/team").with("alert", "You must leave your current team first."));
    }

    let code = input.invite_code.unwrap_or_default();
    let Some(team) = Team::query().filter(Team::invite_code.eq(code.trim())).first().await? else {
        return Ok(Redirect::to("/team/new").with("alert", "Invalid invite code."));
    };

    team.members().attach(&user).await?;
    claims::sync_new_member(&team, &user).await?;

    Ok(Redirect::to("/team").with("notice", format!("Joined {}!", team.name)))
}

/// Leaves the team, deleting it when the last member goes. Teams that finished a hunt are locked.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(team) = user.team().await? else {
        return Ok(not_in_team());
    };

    if team.has_completed_adventures().await? {
        return Ok(Redirect::to("/team").with("alert", "You cannot leave a team that has claimed treasure."));
    }

    team.members().detach(&user).await?;
    if team.members().count().await? == 0 {
        team.delete().await?;
    }

    Ok(Redirect::to("/dashboard").with("notice", "You left the team."))
}
