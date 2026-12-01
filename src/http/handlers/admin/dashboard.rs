use std::collections::BTreeSet;

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Adventure, AdventureStatus, Clue, Hunt, HuntStatus, Location, User};

#[derive(Serialize)]
struct Stats {
    users_total: u64,
    users_admin: u64,
    users_flagged: u64,
    locations_total: u64,
    locations_tags: usize,
    hunts_total: u64,
    hunts_draft: u64,
    hunts_approved: u64,
    hunts_archived: u64,
    hunts_tags: usize,
    clues_total: u64,
    adventures_total: u64,
    adventures_in_progress: u64,
    adventures_completed: u64,
}

pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("Admin"));
    let flagged_users = User::query()
        .filter(User::flagged_at.is_not_null())
        .order_by(User::flagged_at.desc())
        .get()
        .await?;

    let stats = Stats {
        users_total: User::query().count().await?,
        users_admin: User::query().filter(User::admin.eq(true)).count().await?,
        users_flagged: flagged_users.len() as u64,
        locations_total: Location::query().count().await?,
        locations_tags: unique_tags(Location::query().pluck(Location::tags).await?),
        hunts_total: Hunt::query().count().await?,
        hunts_draft: Hunt::query().filter(Hunt::status.eq(HuntStatus::Draft)).count().await?,
        hunts_approved: Hunt::query()
            .filter(Hunt::status.eq(HuntStatus::Approved))
            .count()
            .await?,
        hunts_archived: Hunt::query()
            .filter(Hunt::status.eq(HuntStatus::Archived))
            .count()
            .await?,
        hunts_tags: unique_tags(Hunt::query().pluck(Hunt::tags).await?),
        clues_total: Clue::query().count().await?,
        adventures_total: Adventure::query().count().await?,
        adventures_in_progress: Adventure::query().filter(Adventure::is_active()).count().await?,
        adventures_completed: Adventure::query()
            .filter(Adventure::status.eq(AdventureStatus::Completed))
            .count()
            .await?,
    };

    let flagged_users: Vec<serde_json::Value> = flagged_users
        .iter()
        .map(|user| {
            serde_json::json!({
                "id": user.id,
                "name": user.display_name(),
                "email": user.email,
                "flag_reason": user.flag_reason,
                "flagged_at": user.flagged_at,
            })
        })
        .collect();

    Ok(inertia::render("Admin/Dashboard", props! { stats, flagged_users }))
}

fn unique_tags(tag_lists: Vec<laravel::db::Json<Vec<String>>>) -> usize {
    tag_lists
        .into_iter()
        .flat_map(|tags| tags.0)
        .collect::<BTreeSet<_>>()
        .len()
}
