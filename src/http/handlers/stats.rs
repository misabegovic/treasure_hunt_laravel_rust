use std::collections::BTreeSet;

use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Clue, Hunt, Location};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    hunts: u64,
    clues: u64,
    locations: u64,
    cities: usize,
    countries: usize,
    generated_at: Timestamp,
}

/// Public platform statistics, cached for five minutes.
pub async fn index() -> laravel::Result<Json<Stats>> {
    let stats = cache::remember("platform_stats", 5.minutes(), async || calculate().await).await?;

    Ok(Json(stats))
}

async fn calculate() -> laravel::Result<Stats> {
    let approved_hunt_ids = Hunt::query().filter(Hunt::is_approved()).select_column(Hunt::id);
    let cities: BTreeSet<String> = Location::query().pluck(Location::city).await?.into_iter().collect();
    let countries: BTreeSet<String> = Location::query().pluck(Location::country).await?.into_iter().collect();

    Ok(Stats {
        hunts: Hunt::query().filter(Hunt::is_approved()).count().await?,
        clues: Clue::query()
            .filter(Clue::hunt_id.is_in(approved_hunt_ids))
            .count()
            .await?,
        locations: Location::query().count().await?,
        cities: cities.len(),
        countries: countries.len(),
        generated_at: laravel::now().into(),
    })
}
