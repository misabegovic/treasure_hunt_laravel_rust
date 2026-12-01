use laravel::model::update;
use laravel::time::{Timestamp, ToSpan};

use crate::models::Adventure;

pub const MAX_ACCURACY_METERS: f64 = 150.0;
pub const MIN_CHECK_INTERVAL_SECONDS: i64 = 3;

/// Rejects location checks with a weak GPS fix or sent too quickly, then records the check.
/// Returns the message to show the player when the check is rejected.
pub async fn check(
    adventure: &mut Adventure,
    lat: f64,
    long: f64,
    accuracy: Option<f64>,
) -> laravel::Result<Result<(), String>> {
    if let Some(accuracy) = accuracy.filter(|accuracy| *accuracy > MAX_ACCURACY_METERS) {
        return Ok(Err(format!(
            "GPS signal too weak (±{}m). Move outdoors for better accuracy.",
            accuracy.round()
        )));
    }

    let now: Timestamp = laravel::now().into();
    let rate_limited = adventure
        .last_check_at
        .is_some_and(|last| now < last + MIN_CHECK_INTERVAL_SECONDS.seconds());
    if rate_limited {
        return Ok(Err(
            "Too many location checks. Wait a few seconds and try again.".to_owned()
        ));
    }

    update!(adventure {
        last_check_lat: lat,
        last_check_long: long,
        last_check_at: now
    })
    .await?;

    Ok(Ok(()))
}
