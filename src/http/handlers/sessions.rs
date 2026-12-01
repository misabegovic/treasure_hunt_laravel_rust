use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::{dashboard, pages};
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
pub async fn create() -> Page {
    head::merge(Head::new().title("Sign in"));

    inertia::render("Auth/Login", ())
}

/// Signs a player in, throttled like the Rails app: 10 attempts per 3 minutes per IP.
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}", login.request().ip());
    if rate_limit::attempt(&key, Limit::per(10, 3.minutes())).await?.is_err() {
        invalid!(email => "Too many login attempts. Please try again later.");
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        invalid!(email => "Invalid email or password");
    };

    auth.login(&user).await?;
    inertia::flash("notice", "Welcome back!")?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia::clear_history()?;
    inertia::flash("notice", "Logged out successfully")?;

    Ok(redirect!(pages::index))
}
