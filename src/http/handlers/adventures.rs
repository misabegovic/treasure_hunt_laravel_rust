pub mod abandonments;
pub mod claims;
pub mod forced_claims;
pub mod hints;
pub mod location_checks;

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::actions::hints::COOLDOWN_MINUTES;
use crate::actions::progress::Progress;
use crate::events::AdventureProgressed;
use crate::models::{Adventure, AdventurePolicy, AdventureStatus, Clue, Hunt, User};

#[derive(Serialize)]
struct Play {
    status: AdventureStatus,
    hints_used: i32,
    progress: Progress,
    all_solved: bool,
    clue: Option<CurrentClue>,
    hints: Hints,
    solved: Vec<SolvedClue>,
    treasure: Option<Treasure>,
}

#[derive(Serialize)]
struct CurrentClue {
    number: usize,
    title: Option<String>,
    prompt: Option<String>,
    has_hints: bool,
}

#[derive(Serialize)]
struct Hints {
    revealed: Vec<String>,
    all_revealed: bool,
    next_available_at: Option<Timestamp>,
}

#[derive(Serialize)]
struct SolvedClue {
    id: i64,
    name: String,
    city: String,
    country: String,
    description: Option<String>,
    fun_fact: Option<String>,
}

#[derive(Serialize)]
struct Treasure {
    location: String,
    access_code: Option<String>,
    hint: Option<String>,
    image_url: Option<String>,
    claimed_by: Option<String>,
}

pub async fn show(Authenticated(user): Authenticated<User>, mut adventure: Adventure) -> laravel::Result<Page> {
    user.authorize(AdventurePolicy::view, &adventure).await?;
    adventure.ensure_current_clue().await?;

    let hunt = Hunt::find_or_fail(adventure.hunt_id).await?;
    head::merge(Head::new().title(&hunt.name));

    let team = match user.team().await? {
        Some(team) => {
            let members: Vec<String> = team.members().get().await?.iter().map(User::display_name).collect();
            Some(json!({ "name": team.name, "members": members }))
        }
        None => None,
    };
    let can = json!({
        "play": user.can(AdventurePolicy::play, &adventure).await?,
        "force_claim": user.can(AdventurePolicy::force_claim, &adventure).await?,
    });

    let adventure_id = adventure.id;
    Ok(inertia::render(
        "Adventures/Show",
        props! {
            adventure => json!({ "id": adventure.id }),
            hunt => json!({ "id": hunt.id, "name": hunt.name, "completion_message": hunt.completion_message }),
            team,
            can,
            play => inertia::lazy(async move || play(adventure_id).await)
                .live(inertia::on(&AdventureProgressed { adventure_id })?),
        },
    ))
}

/// Everything about the adventure that changes as it's played...
async fn play(adventure_id: i64) -> laravel::Result<Play> {
    let adventure = Adventure::find_or_fail(adventure_id).await?;
    let hunt = Hunt::query()
        .with_count(Hunt::clues)
        .find_or_fail(adventure.hunt_id)
        .await?;

    let current = match adventure.current_clue_id {
        Some(id) if adventure.is_in_progress() => Clue::find(id).await?,
        _ => None,
    };
    let all_hints = current.as_ref().map(|clue| clue.hints.0.clone()).unwrap_or_default();
    let next_available_at = adventure
        .last_hint_revealed_at
        .map(|at| at + COOLDOWN_MINUTES.minutes())
        .filter(|at| *at > Timestamp::from(laravel::now()));

    let solved = Clue::query()
        .filter(Clue::id.is_in(adventure.solved_clue_ids.0.clone()))
        .with(Clue::location)
        .order_by(Clue::id)
        .get()
        .await?
        .into_iter()
        .map(|clue| SolvedClue {
            id: clue.id,
            name: clue.location.name.clone(),
            city: clue.location.city.clone(),
            country: clue.location.country.clone(),
            description: clue.description,
            fun_fact: clue.fun_fact,
        })
        .collect();

    let all_solved = adventure.all_clues_solved().await?;
    let treasure = (all_solved && hunt.has_treasure()).then(|| Treasure {
        location: hunt.treasure_location.clone().unwrap_or_default(),
        access_code: hunt.treasure_access_code.clone(),
        hint: hunt.treasure_hint.clone(),
        image_url: hunt
            .treasure_image_path
            .as_ref()
            .map(|_| format!("/hunts/{}/treasure-image", hunt.id)),
        claimed_by: hunt.treasure_claimed_by.clone().filter(|_| hunt.is_treasure_claimed()),
    });

    Ok(Play {
        status: adventure.status,
        hints_used: adventure.hints_used,
        progress: Progress::new(adventure.solved_count(), hunt.clues.count()),
        all_solved,
        clue: current.as_ref().map(|clue| CurrentClue {
            number: adventure.solved_count() + 1,
            title: clue.title.clone(),
            prompt: clue.prompt().map(str::to_owned),
            has_hints: !clue.hints.is_empty(),
        }),
        hints: Hints {
            all_revealed: !all_hints.is_empty() && all_hints.iter().all(|hint| adventure.revealed_hints.contains(hint)),
            revealed: adventure.revealed_hints.0.clone(),
            next_available_at,
        },
        solved,
        treasure,
    })
}
