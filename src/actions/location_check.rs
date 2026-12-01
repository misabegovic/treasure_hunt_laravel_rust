use laravel::model::update;
use laravel::time::ToSpan;
use serde::Serialize;

use crate::actions::distance;
use crate::models::{Adventure, Location};

pub const CLAIM_TOKEN_MINUTES: i64 = 2;

/// Location checks fall back to a tighter radius than `Location::radius`, as in the Rails app...
pub const DEFAULT_CHECK_RADIUS: i32 = 50;

#[derive(Debug, Clone, Serialize)]
pub struct Temperature {
    pub message: &'static str,
    pub level: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocationCheck {
    pub can_claim: bool,
    pub claim_token: Option<String>,
    pub distance: f64,
    pub unlock_radius: i32,
    pub temperature: Temperature,
}

/// Measures how far the player is from the clue's location. Within the unlock radius, it
/// issues a short-lived claim token that the player must present to claim the clue.
pub async fn check(
    adventure: &mut Adventure,
    location: &Location,
    lat: f64,
    long: f64,
) -> laravel::Result<LocationCheck> {
    let distance = distance::haversine(lat, long, location.lat, location.long);
    let unlock_radius = location.unlock_radius.unwrap_or(DEFAULT_CHECK_RADIUS);
    let can_claim = distance <= f64::from(unlock_radius);

    let claim_token = if can_claim {
        let token = laravel::str::random(64);
        update!(adventure {
            current_clue_claim_token: &token,
            current_clue_claim_token_expires_at: laravel::now() + CLAIM_TOKEN_MINUTES.minutes(),
        })
        .await?;
        Some(token)
    } else {
        None
    };

    Ok(LocationCheck {
        can_claim,
        claim_token,
        distance: (distance * 100.0).round() / 100.0,
        unlock_radius,
        temperature: temperature(distance),
    })
}

pub fn temperature(distance: f64) -> Temperature {
    let (message, level) = match distance {
        d if d <= 50.0 => ("🔥 You're very close! Time to claim!", "hot"),
        d if d <= 100.0 => ("🟠 You're warm! Look around carefully.", "warm"),
        d if d <= 200.0 => ("🟡 Getting closer! Keep going.", "closer"),
        _ => ("🔵 Keep searching — you're far away.", "cold"),
    };

    Temperature { message, level }
}
