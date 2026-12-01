use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> View {
    view("sessions.create", ())
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}", login.request().ip());
    if rate_limit::attempt(&key, Limit::per(10, 3.minutes())).await?.is_err() {
        return Ok(redirect!(create).with("alert", "Too many login attempts. Please try again later."));
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        return Ok(redirect!(create).with("alert", "Invalid email or password"));
    };

    auth.login(&user).await?;

    Ok(Redirect::intended(dashboard::show, ()).with("notice", "Welcome back!"))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("notice", "Logged out successfully"))
}
