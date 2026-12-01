use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::leaderboard::{self, Entry};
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
    hunt: Hunt,
    numeral: String,
    entries: Vec<Ranked>,
    /// The player's own entry when it isn't on the page shown...
    you: Option<Ranked>,
    page: usize,
    total_pages: usize,
    total_entries: usize,
    from: usize,
    to: usize,
    prev_url: Option<String>,
    next_url: Option<String>,
}

pub async fn index(auth: Auth<User>, request: Request) -> laravel::Result<View> {
    let user = auth.user().await?;
    let team = match &user {
        Some(user) => user.team().await?,
        None => None,
    };
    let pages = requested_pages(&request);

    let hunts = Hunt::query()
        .filter(Hunt::is_playable())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await?;
    let mut rankings = leaderboard::hunt_rankings(&hunts).await?;

    let boards: Vec<Board> = hunts
        .into_iter()
        .enumerate()
        .map(|(index, hunt)| {
            let ranked: Vec<Ranked> = rankings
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

            board(hunt, index, ranked, &pages)
        })
        .collect();

    Ok(view("leaderboard.index", data! { boards }))
}

fn board(hunt: Hunt, index: usize, ranked: Vec<Ranked>, pages: &HashMap<i64, usize>) -> Board {
    let total_entries = ranked.len();
    let total_pages = total_entries.div_ceil(PER_PAGE);
    let page = pages.get(&hunt.id).copied().unwrap_or(1).max(1).min(total_pages.max(1));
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
        numeral: ROUTE_NUMERALS
            .get(index)
            .map_or_else(|| (index + 1).to_string(), |n| (*n).to_owned()),
        page,
        total_pages,
        total_entries,
        from: from + 1,
        to: (page * PER_PAGE).min(total_entries),
        prev_url: (page > 1).then(|| page_url(pages, hunt.id, page - 1)),
        next_url: (page < total_pages).then(|| page_url(pages, hunt.id, page + 1)),
        entries,
        you,
        hunt,
    }
}

/// A link to another page of one hunt's board that keeps every other board on its current page...
fn page_url(pages: &HashMap<i64, usize>, hunt_id: i64, page: usize) -> String {
    let mut pages: Vec<(i64, usize)> = pages.iter().map(|(id, page)| (*id, *page)).collect();
    pages.retain(|(id, _)| *id != hunt_id);
    pages.push((hunt_id, page));
    pages.sort_unstable();

    let query: Vec<String> = pages.iter().map(|(id, page)| format!("page_{id}={page}")).collect();
    format!("/leaderboard?{}#hunt-{hunt_id}", query.join("&"))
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
