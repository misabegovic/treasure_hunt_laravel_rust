use std::collections::BTreeMap;

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::actions::progress::Progress;
use crate::models::{Adventure, Hunt, Team, TeamMembership, User};

#[derive(Serialize)]
struct TeamRow {
    #[serde(flatten)]
    team: Team,
    member_count: u64,
}

#[derive(Serialize)]
struct Member {
    email: String,
    joined_at: Option<laravel::time::Timestamp>,
}

#[derive(Serialize)]
struct HuntProgress {
    name: String,
    progress: Progress,
    completed: bool,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Teams"));
    let teams = Team::query()
        .with_count(Team::members)
        .order_by(Team::created_at.desc())
        .get()
        .await?;
    let teams: Vec<TeamRow> = teams
        .into_iter()
        .map(|team| TeamRow {
            member_count: team.members.count(),
            team,
        })
        .collect();

    Ok(inertia::render("Admin/Teams/Index", props! { teams }))
}

pub async fn show(team: Team) -> laravel::Result<Page> {
    head::merge(Head::new().title(&team.name));
    let memberships = TeamMembership::query()
        .filter(TeamMembership::team_id.eq(team.id))
        .with(TeamMembership::user)
        .get()
        .await?;
    let mut members: Vec<(&User, Option<laravel::time::Timestamp>)> =
        memberships.iter().map(|m| (&*m.user, m.created_at)).collect();
    members.sort_by_key(|(user, _)| user.created_at);
    let member_ids: Vec<i64> = members.iter().map(|(user, _)| user.id).collect();
    let members: Vec<Member> = members
        .into_iter()
        .map(|(user, joined_at)| Member {
            email: user.email.clone(),
            joined_at,
        })
        .collect();

    let progress = hunt_progress(&member_ids).await?;

    Ok(inertia::render("Admin/Teams/Show", props! { team, members, progress }))
}

async fn hunt_progress(member_ids: &[i64]) -> laravel::Result<Vec<HuntProgress>> {
    let adventures = Adventure::query()
        .filter(Adventure::user_id.is_in(member_ids.to_vec()))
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
