pub mod invite_code;
pub mod membership;

use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::broadcast::Channel;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::progress::Progress;
use crate::events::{LeaderboardChanged, TeamChanged};
use crate::models::{Adventure, Hunt, Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewTeam {
    #[validate(required, max_length(50))]
    name: String,
}

#[derive(Serialize)]
struct Member {
    id: i64,
    name: String,
}

#[derive(Serialize)]
struct HuntProgress {
    name: String,
    progress: Progress,
    completed: bool,
}

/// The player's crew: invite code, members and progress (live as teammates play).
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(team) = user.team().await? else {
        inertia::flash("alert", "You are not in a team.")?;
        return Ok(redirect!(create).into_response());
    };
    head::merge(Head::new().title(&team.name));

    let has_completed = team.has_completed_adventures().await?;
    let team_id = team.id;
    let channel = Channel::private(format!("teams.{team_id}"))?;

    Ok(inertia::render(
        "Team/Show",
        props! {
            team => json!({ "id": team.id, "name": team.name, "invite_code": team.invite_code }),
            has_completed,
            members => inertia::lazy(async move || members(team_id).await)
                .live(inertia::on_channel::<TeamChanged>(channel.clone())),
            progress => inertia::lazy(async move || progress(team_id).await)
                .live(inertia::on_channel::<TeamChanged>(channel)),
        },
    )
    .into_response())
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.team().await?.is_some() {
        inertia::flash("notice", "You are already in a team.")?;
        return Ok(redirect!(show).into_response());
    }
    head::merge(Head::new().title("Team up"));

    Ok(inertia::render("Team/Create", ()).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTeam>,
) -> laravel::Result<Redirect> {
    if user.team().await?.is_some() {
        inertia::flash("alert", "You are already in a team.")?;
        return Ok(redirect!(show));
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
    LeaderboardChanged { hunt_id: None }.dispatch().await?;
    inertia::flash("notice", "Team created!")?;

    Ok(redirect!(show))
}

async fn members(team_id: i64) -> laravel::Result<Vec<Member>> {
    let team = Team::find_or_fail(team_id).await?;

    Ok(team
        .members()
        .query()
        .order_by(User::created_at)
        .get()
        .await?
        .iter()
        .map(|member| Member {
            id: member.id,
            name: member.display_name(),
        })
        .collect())
}

/// Each hunt the crew has played, with the furthest any member got...
async fn progress(team_id: i64) -> laravel::Result<Vec<HuntProgress>> {
    let member_ids = Team::find_or_fail(team_id)
        .await?
        .members()
        .query()
        .pluck(User::id)
        .await?;
    let adventures = Adventure::query()
        .filter(Adventure::user_id.is_in(member_ids))
        .get()
        .await?;
    let hunts = Hunt::query()
        .filter(Hunt::id.is_in(adventures.iter().map(|a| a.hunt_id).collect::<Vec<_>>()))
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
            HuntProgress {
                name: hunt.name.clone(),
                progress: Progress::new(
                    adventures.iter().map(|a| a.solved_count()).max().unwrap_or(0),
                    hunt.clues.count(),
                ),
                completed: adventures.iter().any(|a| a.is_completed()),
            }
        })
        .collect())
}
