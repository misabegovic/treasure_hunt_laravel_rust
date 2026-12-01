use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::hints::{self, HintOutcome};
use crate::http::handlers::adventures::authorize;
use crate::http::handlers::adventures::location_checks::error;
use crate::models::{Adventure, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut adventure: Adventure,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    authorize(&user, &adventure)?;

    let response = match hints::reveal(&mut adventure).await? {
        HintOutcome::Revealed {
            hint,
            next_hint_available_at,
        } => json!({
            "success": true,
            "hint": hint,
            "hints_used": adventure.hints_used,
            "revealed_hints": adventure.revealed_hints,
            "next_hint_available_at": next_hint_available_at,
        }),
        HintOutcome::AllRevealed => json!({
            "success": true,
            "hints_used": adventure.hints_used,
            "revealed_hints": adventure.revealed_hints,
            "message": "All hints have been revealed",
        }),
        HintOutcome::CoolingDown {
            remaining_seconds,
            next_hint_available_at,
        } => {
            let minutes = (remaining_seconds as f64 / 60.0 * 100.0).round() / 100.0;
            return Ok((
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "error": "Please wait before revealing another hint",
                    "cooldown_remaining": remaining_seconds,
                    "cooldown_remaining_minutes": minutes,
                    "next_hint_available_at": next_hint_available_at,
                })),
            ));
        }
        HintOutcome::Unavailable(message) => return Ok(error(StatusCode::BAD_REQUEST, message)),
    };

    Ok((StatusCode::OK, Json(response)))
}
