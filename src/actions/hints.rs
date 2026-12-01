use laravel::db::Json;
use laravel::model::update;
use laravel::time::{Timestamp, ToSpan};
use rand::seq::IndexedRandom;

use crate::models::{Adventure, Clue};

pub const COOLDOWN_MINUTES: i64 = 30;

#[derive(Debug)]
pub enum HintOutcome {
    /// A new hint was revealed.
    Revealed {
        hint: String,
        next_hint_available_at: Timestamp,
    },
    /// Every hint of the current clue is already revealed.
    AllRevealed,
    /// The previous hint was revealed less than the cooldown ago.
    CoolingDown {
        remaining_seconds: i64,
        next_hint_available_at: Timestamp,
    },
    /// No hint can be revealed, with the reason.
    Unavailable(&'static str),
}

/// Reveals a random unrevealed hint of the adventure's current clue, at most one per cooldown.
pub async fn reveal(adventure: &mut Adventure) -> laravel::Result<HintOutcome> {
    adventure.refresh().await?;
    adventure.ensure_current_clue().await?;

    let Some(clue) = current_clue(adventure).await? else {
        return Ok(HintOutcome::Unavailable("No current clue available"));
    };
    if clue.hints.is_empty() {
        return Ok(HintOutcome::Unavailable("No hints available for this clue"));
    }

    let unrevealed: Vec<&String> = clue
        .hints
        .iter()
        .filter(|hint| !adventure.revealed_hints.contains(hint))
        .collect();
    let Some(hint) = unrevealed.choose(&mut rand::rng()).map(|hint| (*hint).clone()) else {
        return Ok(HintOutcome::AllRevealed);
    };

    let now: Timestamp = laravel::now().into();
    if let Some(last) = adventure.last_hint_revealed_at {
        let next_hint_available_at = last + COOLDOWN_MINUTES.minutes();
        if now < next_hint_available_at {
            let remaining_seconds = next_hint_available_at.as_second() - now.as_second();
            return Ok(HintOutcome::CoolingDown {
                remaining_seconds,
                next_hint_available_at,
            });
        }
    }

    let mut revealed = adventure.revealed_hints.0.clone();
    revealed.push(hint.clone());
    update!(adventure {
        revealed_hints: Json(revealed),
        hints_used += 1,
        last_hint_revealed_at: now,
    })
    .await?;

    Ok(HintOutcome::Revealed {
        hint,
        next_hint_available_at: now + COOLDOWN_MINUTES.minutes(),
    })
}

async fn current_clue(adventure: &Adventure) -> laravel::Result<Option<Clue>> {
    match adventure.current_clue_id {
        Some(id) => Clue::find(id).await,
        None => Ok(None),
    }
}
