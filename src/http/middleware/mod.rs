use laravel::http::{Next, Request, Response, middleware};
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

    Ok(next.run(request).await)
}
