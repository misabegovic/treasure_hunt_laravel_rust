use laravel::db;
use laravel::model::update;

use crate::events::{AdventureProgressed, LeaderboardChanged, TeamChanged};
use crate::models::{Adventure, Team, User};

/// Claims the adventure's current clue with the token from a successful location check, or
/// without one when an admin forces the claim. On success, teammates' in-progress adventures
/// on the same hunt get the clue too. Returns the message to show when the claim is refused.
pub async fn claim(
    adventure_id: i64,
    claim_token: Option<&str>,
    force: bool,
) -> laravel::Result<Result<(), &'static str>> {
    db::transaction(async |_| {
        let mut adventure = Adventure::query()
            .filter(Adventure::id.eq(adventure_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if !force && let Err(message) = verify_token(&mut adventure, claim_token).await? {
            return Ok(Err(message));
        }

        if !adventure.solve_current_clue().await? {
            return Ok(Err("Could not claim clue"));
        }

        update!(adventure {
            current_clue_claim_token: None::<String>,
            current_clue_claim_token_expires_at: None::<laravel::time::Timestamp>,
        })
        .await?;

        let advanced = share_with_team(&adventure).await?;

        for adventure_id in advanced {
            AdventureProgressed { adventure_id }.dispatch().await?;
        }
        if let Some(team) = team_of(adventure.user_id).await? {
            TeamChanged { team_id: team.id }.dispatch().await?;
        }
        LeaderboardChanged {
            hunt_id: Some(adventure.hunt_id),
        }
        .dispatch()
        .await?;

        Ok(Ok(()))
    })
    .await
}

async fn verify_token(
    adventure: &mut Adventure,
    claim_token: Option<&str>,
) -> laravel::Result<Result<(), &'static str>> {
    if adventure.current_clue_id.is_none() {
        return Ok(Err("No clue to solve"));
    }

    let Some(claim_token) = claim_token.filter(|token| !token.trim().is_empty()) else {
        return Ok(Err("Claim token is required"));
    };

    if adventure
        .current_clue_claim_token_expires_at
        .is_some_and(|expires_at| expires_at < laravel::now().into())
    {
        update!(adventure {
            current_clue_claim_token: None::<String>,
            current_clue_claim_token_expires_at: None::<laravel::time::Timestamp>,
        })
        .await?;
        return Ok(Err("Claim token has expired"));
    }

    if adventure.current_clue_claim_token.as_deref() != Some(claim_token) {
        return Ok(Err("Invalid claim token"));
    }

    Ok(Ok(()))
}

/// Gives the clue just solved to every teammate who is playing the same hunt, returning the
/// teammates' adventures that moved on...
async fn share_with_team(adventure: &Adventure) -> laravel::Result<Vec<i64>> {
    let mut advanced = Vec::new();
    let Some(solved_clue_id) = adventure.solved_clue_ids.last().copied() else {
        return Ok(advanced);
    };
    let Some(team) = team_of(adventure.user_id).await? else {
        return Ok(advanced);
    };

    let teammate_ids: Vec<i64> = team
        .members()
        .query()
        .filter(User::id.ne(adventure.user_id))
        .pluck(User::id)
        .await?;

    let teammate_adventures = Adventure::query()
        .filter(Adventure::user_id.is_in(teammate_ids))
        .filter(Adventure::hunt_id.eq(adventure.hunt_id) & Adventure::is_active())
        .get()
        .await?;

    for mut teammate_adventure in teammate_adventures {
        if teammate_adventure.has_solved(solved_clue_id) {
            continue;
        }

        let mut solved = teammate_adventure.solved_clue_ids.0.clone();
        solved.push(solved_clue_id);
        teammate_adventure.advance_to(solved).await?;
        advanced.push(teammate_adventure.id);
    }

    Ok(advanced)
}

async fn team_of(user_id: i64) -> laravel::Result<Option<Team>> {
    match User::find(user_id).await? {
        Some(user) => user.team().await,
        None => Ok(None),
    }
}

/// Merges a new member's progress with their teammates' in-progress adventures on the same hunts...
pub async fn sync_new_member(team: &Team, new_member: &User) -> laravel::Result<()> {
    let teammate_ids: Vec<i64> = team
        .members()
        .query()
        .filter(User::id.ne(new_member.id))
        .pluck(User::id)
        .await?;

    let teammate_adventures = Adventure::query()
        .filter(Adventure::user_id.is_in(teammate_ids) & Adventure::is_active())
        .get()
        .await?;

    for teammate_adventure in teammate_adventures {
        let Some(mut adventure) = Adventure::query()
            .filter(Adventure::user_id.eq(new_member.id))
            .filter(Adventure::hunt_id.eq(teammate_adventure.hunt_id) & Adventure::is_active())
            .first()
            .await?
        else {
            continue;
        };

        let mut solved = adventure.solved_clue_ids.0.clone();
        for clue_id in teammate_adventure.solved_clue_ids.iter() {
            if !solved.contains(clue_id) {
                solved.push(*clue_id);
            }
        }
        if solved.len() == adventure.solved_count() {
            continue;
        }

        adventure.advance_to(solved).await?;
        AdventureProgressed {
            adventure_id: adventure.id,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
