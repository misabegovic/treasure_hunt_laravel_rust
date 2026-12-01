use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::leaderboard::{self, Overall};
use crate::actions::progress::Progress;
use crate::models::{Adventure, AdventureStatus, Hunt, User};

const ROUTE_NUMERALS: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];

#[derive(Serialize)]
struct Route {
    hunt: Hunt,
    numeral: &'static str,
    state: &'static str,
    adventure_id: Option<i64>,
    progress: Progress,
}

#[derive(Serialize)]
struct Explorer {
    #[serde(flatten)]
    entry: Overall,
    is_current: bool,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let team = user.team().await?;
    let adventures = user
        .adventures()
        .filter(Adventure::status.is_in([AdventureStatus::InProgress, AdventureStatus::Completed]))
        .order_by(Adventure::updated_at.desc())
        .get()
        .await?;
    let hunts = Hunt::query()
        .filter(Hunt::is_playable())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await?;

    let explorers: Vec<Explorer> = leaderboard::overall(&hunts, 5)
        .await?
        .into_iter()
        .map(|entry| Explorer {
            is_current: leaderboard::is_current(&entry.name, entry.team, &user, team.as_ref()),
            entry,
        })
        .collect();

    let routes: Vec<Route> = hunts
        .into_iter()
        .enumerate()
        .map(|(index, hunt)| route(hunt, index, &adventures))
        .collect();

    Ok(view(
        "dashboard.show",
        data! { routes, explorers, team, greeting => greeting(&user) },
    ))
}

fn route(hunt: Hunt, index: usize, adventures: &[Adventure]) -> Route {
    let active = adventures.iter().find(|a| a.hunt_id == hunt.id && a.is_in_progress());
    let completed = adventures.iter().find(|a| a.hunt_id == hunt.id && a.is_completed());
    let adventure = active.or(completed);

    let state = match (active, completed) {
        (Some(_), _) => "active",
        (None, Some(_)) => "done",
        _ => "idle",
    };

    Route {
        numeral: ROUTE_NUMERALS.get(index).copied().unwrap_or(""),
        state,
        adventure_id: adventure.map(|a| a.id),
        progress: Progress::new(adventure.map_or(0, Adventure::solved_count), hunt.clues.count()),
        hunt,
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
