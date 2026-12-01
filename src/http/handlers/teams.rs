use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::progress::Progress;
use crate::models::{Adventure, Hunt, Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewTeam {
    #[validate(required, max_length(50))]
    name: String,
}

#[derive(Serialize)]
struct Member {
    name: String,
    initial: String,
    is_you: bool,
}

#[derive(Serialize)]
struct HuntProgress {
    name: String,
    progress: Progress,
    completed: bool,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(team) = user.team().await? else {
        return Ok(not_in_team().into_response());
    };

    let members = team.members().query().order_by(User::created_at).get().await?;
    let hunt_progress = hunt_progress(&members).await?;
    let has_completed = team.has_completed_adventures().await?;
    let members: Vec<Member> = members
        .iter()
        .map(|member| {
            let name = member.display_name();
            Member {
                initial: name
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().collect())
                    .unwrap_or_default(),
                is_you: member.id == user.id,
                name,
            }
        })
        .collect();

    Ok(view("teams.show", data! { team, members, hunt_progress, has_completed }).into_response())
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.team().await?.is_some() {
        return Ok(Redirect::to("/team")
            .with("notice", "You are already in a team.")
            .into_response());
    }

    Ok(view("teams.create", ()).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTeam>,
) -> laravel::Result<Redirect> {
    if user.team().await?.is_some() {
        return Ok(Redirect::to("/team").with("alert", "You are already in a team."));
    }
    if Team::named(&input.name).await?.is_some() {
        invalid!(name => "The name has already been taken.");
    }

    let team = create!(Team {
        name: &input.name,
        invite_code: Team::generate_invite_code()
    })
    .await?;
    team.members().attach(&user).await?;

    Ok(Redirect::to("/team").with("notice", "Team created!"))
}

pub(crate) fn not_in_team() -> Redirect {
    Redirect::to("/team/new").with("alert", "You are not in a team.")
}

/// Each hunt the crew has played, with the furthest any member got...
async fn hunt_progress(members: &[User]) -> laravel::Result<Vec<HuntProgress>> {
    let adventures = Adventure::query()
        .filter(Adventure::user_id.is_in(members.iter().map(|m| m.id).collect::<Vec<_>>()))
        .get()
        .await?;
    let hunt_ids: Vec<i64> = adventures.iter().map(|a| a.hunt_id).collect();
    let hunts = Hunt::query()
        .filter(Hunt::id.is_in(hunt_ids))
        .with_count(Hunt::clues)
        .order_by(Hunt::id)
        .get()
        .await?;

    let mut by_hunt: BTreeMap<i64, Vec<&Adventure>> = BTreeMap::new();
    for adventure in &adventures {
        by_hunt.entry(adventure.hunt_id).or_default().push(adventure);
    }

    Ok(hunts
        .iter()
        .map(|hunt| {
            let adventures = by_hunt.get(&hunt.id).map(Vec::as_slice).unwrap_or_default();
            let solved = adventures.iter().map(|a| a.solved_count()).max().unwrap_or(0);
            HuntProgress {
                name: hunt.name.clone(),
                progress: Progress::new(solved, hunt.clues.count()),
                completed: adventures.iter().any(|a| a.is_completed()),
            }
        })
        .collect())
}
