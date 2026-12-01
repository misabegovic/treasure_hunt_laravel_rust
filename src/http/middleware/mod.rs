use laravel::http::{IntoResponse, Next, Request, Response, middleware};
use laravel::view;

use crate::models::User;

/// Shares the signed-in user and their team with every view rendered for this request...
#[middleware]
pub async fn share_current_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let team = match &user {
        Some(user) => user.team().await?,
        None => None,
    };

    view::share("is_admin", user.as_ref().is_some_and(|user| user.admin));
    view::share("current_user_name", user.as_ref().map(User::display_name));
    view::share("current_team", team);
    view::share("current_user", user);
    view::share("current_path", request.uri().path().to_owned());

    Ok(next.run(request).await)
}

/// Lets only admins through; everyone else goes home with an alert.
#[middleware]
pub async fn require_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    if !user.is_some_and(|user| user.admin) {
        return Ok(laravel::http::Redirect::to("/")
            .with("alert", "You must be an admin to access this page.")
            .into_response());
    }

    Ok(next.run(request).await)
}
