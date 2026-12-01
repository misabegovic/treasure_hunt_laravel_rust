use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::claims;
use crate::events::{LeaderboardChanged, TeamChanged};
use crate::http::handlers::{dashboard, team};
use crate::models::{Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct JoinTeam {
    #[transform(uppercase)]
    #[validate(required)]
    invite_code: String,
}

/// Joins a team by invite code, merging the new member's progress with the crew's.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<JoinTeam>,
) -> laravel::Result<Redirect> {
    if user.team().await?.is_some() {
        inertia::flash("alert", "You must leave your current team first.")?;
        return Ok(redirect!(team::show));
    }

    let Some(team) = Team::query()
        .filter(Team::invite_code.eq(input.invite_code.trim()))
        .first()
        .await?
    else {
        laravel::validation::invalid!(invite_code => "Invalid invite code.");
    };

    team.members().attach(&user).await?;
    claims::sync_new_member(&team, &user).await?;
    TeamChanged { team_id: team.id }.dispatch().await?;
    LeaderboardChanged { hunt_id: None }.dispatch().await?;
    inertia::flash("notice", format!("Joined {}!", team.name))?;

    Ok(redirect!(team::show))
}

/// Leaves the team, deleting it when the last member goes. Teams that finished a hunt are locked.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(team) = user.team().await? else {
        return Ok(redirect!(team::create));
    };

    if team.has_completed_adventures().await? {
        inertia::flash("alert", "You cannot leave a team that has claimed treasure.")?;
        return Ok(redirect!(team::show));
    }

    team.members().detach(&user).await?;
    let team_id = team.id;
    if team.members().count().await? == 0 {
        team.delete().await?;
    } else {
        TeamChanged { team_id }.dispatch().await?;
    }
    LeaderboardChanged { hunt_id: None }.dispatch().await?;
    inertia::flash("notice", "You left the team.")?;

    Ok(redirect!(dashboard::show))
}
