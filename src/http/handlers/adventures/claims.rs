use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::claims;
use crate::http::handlers::adventures::authorize;
use crate::http::handlers::adventures::location_checks::error;
use crate::models::{Adventure, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ClaimClue {
    claim_token: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    adventure: Adventure,
    Valid(input): Valid<ClaimClue>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    authorize(&user, &adventure)?;

    claimed(
        adventure.id,
        claims::claim(adventure.id, input.claim_token.as_deref(), false).await?,
    )
    .await
}

pub(super) async fn claimed(
    adventure_id: i64,
    outcome: Result<(), &'static str>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    if let Err(message) = outcome {
        return Ok(error(StatusCode::UNAUTHORIZED, message));
    }

    let adventure = Adventure::find_or_fail(adventure_id).await?;
    let all_solved = adventure.all_clues_solved().await?;

    Ok((
        StatusCode::OK,
        Json(json!({ "success": true, "all_solved": all_solved })),
    ))
}
