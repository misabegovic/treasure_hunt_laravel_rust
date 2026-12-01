use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{dashboard, pages, sessions};

pub fn routes(route: &mut Router) {
    route.get("/", pages::index);
    route.redirect("/home", "/");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });
    route.delete("/logout", sessions::destroy);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
