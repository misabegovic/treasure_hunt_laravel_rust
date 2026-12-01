pub mod abandonments;
pub mod claims;
pub mod forced_claims;
pub mod hints;
pub mod location_checks;

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions::hints::COOLDOWN_MINUTES;
use crate::actions::progress::Progress;
use crate::models::{Adventure, AdventureStatus, Clue, Hunt, User};

pub async fn show(Authenticated(user): Authenticated<User>, mut adventure: Adventure) -> laravel::Result<View> {
    authorize(&user, &adventure)?;

    adventure.ensure_current_clue().await?;

    let hunt = Hunt::query()
        .with_count(Hunt::clues)
        .find_or_fail(adventure.hunt_id)
        .await?;
    let current_clue = match adventure.current_clue_id {
        Some(id) if adventure.is_in_progress() => Clue::find(id).await?,
        _ => None,
    };
    let solved_clues = Clue::query()
        .filter(Clue::id.is_in(adventure.solved_clue_ids.0.clone()))
        .with(Clue::location)
        .order_by(Clue::id)
        .get()
        .await?;
    let all_solved = adventure.all_clues_solved().await?;
    let progress = Progress::new(adventure.solved_count(), hunt.clues.count());

    let team = user.team().await?;
    let team_members = match &team {
        Some(team) => team.members().get().await?.iter().map(User::display_name).collect(),
        None => Vec::new(),
    };

    let clue_prompt = current_clue.as_ref().and_then(Clue::prompt).map(str::to_owned);
    let clue_number = adventure.solved_count() + 1;
    let all_hints = current_clue
        .as_ref()
        .map(|clue| clue.hints.0.clone())
        .unwrap_or_default();
    let last_hint_revealed_at_ms = adventure.last_hint_revealed_at.map_or(0, |at| at.as_millisecond());

    Ok(view(
        "adventures.show",
        data! {
            status_label => status_label(adventure.status),
            adventure,
            hunt,
            current_clue,
            clue_prompt,
            clue_number,
            all_hints,
            last_hint_revealed_at_ms,
            cooldown_minutes => COOLDOWN_MINUTES,
            solved_clues,
            all_solved,
            progress,
            team,
            team_members,
            user_email => &user.email,
        },
    ))
}

/// Players may only see their own adventures; admins may see everyone's...
pub fn authorize(user: &User, adventure: &Adventure) -> laravel::Result<()> {
    if adventure.user_id != user.id && !user.admin {
        return Err(laravel::abort(404));
    }

    Ok(())
}

fn status_label(status: AdventureStatus) -> &'static str {
    match status {
        AdventureStatus::InProgress => "In progress",
        AdventureStatus::Completed => "Completed",
        AdventureStatus::Abandoned => "Abandoned",
    }
}
