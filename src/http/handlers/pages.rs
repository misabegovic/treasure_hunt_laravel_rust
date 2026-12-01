use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::{Hunt, User};

pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    if auth.check().await? {
        return Ok(redirect!(dashboard::show).into_response());
    }

    let hunts = Hunt::query()
        .filter(Hunt::is_approved())
        .with_count(Hunt::clues)
        .order_by(Hunt::name)
        .get()
        .await?;

    Ok(view("pages.index", data! { hunts }).into_response())
}
