use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::admin::dashboard;
use crate::models::User;

/// Clears an attendee's anti-cheat flag.
pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let mut user = User::find_or_fail(id).await?;

    update!(user {
        flagged_at: None::<Timestamp>,
        flag_reason: None::<String>
    })
    .await?;
    inertia::flash("notice", format!("{} unflagged.", user.display_name()))?;

    Ok(redirect!(dashboard::show))
}
