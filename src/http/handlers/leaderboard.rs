use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::broadcast::Channel;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::leaderboard::{self, Entry};
use crate::events::LeaderboardChanged;
use crate::models::{Hunt, User};

pub const PER_PAGE: usize = 5;
const ROUTE_NUMERALS: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];

#[derive(Serialize)]
struct Ranked {
    #[serde(flatten)]
    entry: Entry,
    rank: usize,
    pct: u64,
    is_current: bool,
}

#[derive(Serialize)]
struct Board {
    id: i64,
    name: String,
    numeral: String,
    entries: Vec<Ranked>,
    /// The player's own entry when it isn't on the page shown...
    you: Option<Ranked>,
    page: usize,
    pages: usize,
    total: usize,
    from: usize,
    to: usize,
}

/// Per-hunt standings, refreshed live whenever anyone's progress changes.
pub async fn index(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    head::merge(Head::new().title("Leaderboard"));

    let user_id = auth.id().await?;
    let pages = requested_pages(&request);

    Ok(inertia::render(
        "Leaderboard",
        props! {
            boards => inertia::lazy(async move || boards(user_id, pages).await)
                .live(inertia::on_channel::<LeaderboardChanged>(Channel::public("leaderboard")?)),
        },
    ))
}

async fn boards(user_id: Option<i64>, pages: HashMap<i64, usize>) -> laravel::Result<Vec<Board>> {
    let user = match user_id {
        Some(id) => User::find(id).await?,
        None => None,
    };
    let team = match &user {
        Some(user) => user.team().await?,
        None => None,
    };

    let hunts = Hunt::query()
        .filter(Hunt::is_playable())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await?;
    let mut rankings = leaderboard::hunt_rankings(&hunts).await?;

    Ok(hunts
        .into_iter()
        .enumerate()
        .map(|(index, hunt)| {
            let ranked = rankings
                .remove(&hunt.id)
                .unwrap_or_default()
                .into_iter()
                .enumerate()
                .map(|(rank, entry)| Ranked {
                    is_current: user
                        .as_ref()
                        .is_some_and(|user| leaderboard::is_current(&entry.name, entry.team, user, team.as_ref())),
                    pct: if entry.total > 0 {
                        ((entry.solved as f64 / entry.total as f64) * 100.0).round() as u64
                    } else {
                        0
                    },
                    rank,
                    entry,
                })
                .collect();

            let requested = pages.get(&hunt.id).copied();
            board(hunt, index, ranked, requested)
        })
        .collect())
}

fn board(hunt: Hunt, index: usize, ranked: Vec<Ranked>, requested_page: Option<usize>) -> Board {
    let total = ranked.len();
    let pages = total.div_ceil(PER_PAGE);
    let page = requested_page.unwrap_or(1).max(1).min(pages.max(1));
    let from = (page - 1) * PER_PAGE;

    let mut you = None;
    let mut entries = Vec::new();
    for ranked in ranked {
        if (from..from + PER_PAGE).contains(&ranked.rank) {
            entries.push(ranked);
        } else if ranked.is_current && you.is_none() {
            you = Some(ranked);
        }
    }

    Board {
        id: hunt.id,
        name: hunt.name,
        numeral: ROUTE_NUMERALS
            .get(index)
            .map_or_else(|| (index + 1).to_string(), |n| (*n).to_owned()),
        entries,
        you,
        page,
        pages,
        total,
        from: from + 1,
        to: (page * PER_PAGE).min(total),
    }
}

/// Reads the `page_<hunt id>` parameters, so each hunt's board pages independently...
fn requested_pages(request: &Request) -> HashMap<i64, usize> {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            let hunt_id = key.strip_prefix("page_")?.parse().ok()?;
            Some((hunt_id, value.parse().ok()?))
        })
        .collect()
}
