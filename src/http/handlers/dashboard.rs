use laravel::auth::Authenticated;
use laravel::broadcast::Channel;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::actions::leaderboard;
use crate::actions::progress::Progress;
use crate::events::LeaderboardChanged;
use crate::models::{Adventure, AdventureStatus, Hunt, User};

const ROUTE_NUMERALS: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];

#[derive(Serialize)]
struct Route {
    id: i64,
    name: String,
    description: Option<String>,
    numeral: &'static str,
    state: &'static str,
    adventure_id: Option<i64>,
    progress: Progress,
}

#[derive(Serialize)]
struct Explorer {
    name: String,
    team: bool,
    total_solved: usize,
    is_current: bool,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    let adventures = user
        .adventures()
        .filter(Adventure::status.is_in([AdventureStatus::InProgress, AdventureStatus::Completed]))
        .order_by(Adventure::updated_at.desc())
        .get()
        .await?;
    let routes: Vec<Route> = playable_hunts()
        .await?
        .into_iter()
        .enumerate()
        .map(|(index, hunt)| route(hunt, index, &adventures))
        .collect();

    let user_id = user.id;
    Ok(inertia::render(
        "Dashboard",
        props! {
            greeting => greeting(&user),
            routes,
            explorers => inertia::defer(async move || explorers(user_id).await)
                .live(inertia::on_channel::<LeaderboardChanged>(Channel::public("leaderboard")?)),
        },
    ))
}

async fn playable_hunts() -> laravel::Result<Vec<Hunt>> {
    Hunt::query()
        .filter(Hunt::is_playable())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await
}

/// The top five teams or solo players across every hunt...
async fn explorers(user_id: i64) -> laravel::Result<Vec<Explorer>> {
    let user = User::find_or_fail(user_id).await?;
    let team = user.team().await?;
    let hunts = playable_hunts().await?;

    Ok(leaderboard::overall(&hunts, 5)
        .await?
        .into_iter()
        .map(|entry| Explorer {
            is_current: leaderboard::is_current(&entry.name, entry.team, &user, team.as_ref()),
            name: entry.name,
            team: entry.team,
            total_solved: entry.total_solved,
        })
        .collect())
}

fn route(hunt: Hunt, index: usize, adventures: &[Adventure]) -> Route {
    let active = adventures.iter().find(|a| a.hunt_id == hunt.id && a.is_in_progress());
    let completed = adventures.iter().find(|a| a.hunt_id == hunt.id && a.is_completed());
    let adventure = active.or(completed);

    Route {
        id: hunt.id,
        numeral: ROUTE_NUMERALS.get(index).copied().unwrap_or(""),
        state: match (active, completed) {
            (Some(_), _) => "active",
            (None, Some(_)) => "done",
            _ => "idle",
        },
        adventure_id: adventure.map(|a| a.id),
        progress: Progress::new(adventure.map_or(0, Adventure::solved_count), hunt.clues.count()),
        name: hunt.name,
        description: hunt.description,
    }
}

/// The first word of the player's name, capitalized: "ada.lovelace" greets "Ada"...
fn greeting(user: &User) -> String {
    let name = user.display_name();
    let first = name
        .split([' ', '.', '_'])
        .find(|part| !part.is_empty())
        .unwrap_or_default();
    let mut chars = first.chars();

    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect(),
        None => String::new(),
    }
}
