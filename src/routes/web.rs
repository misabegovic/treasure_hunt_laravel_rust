use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{adventures, dashboard, hunts, pages, sessions};

pub fn routes(route: &mut Router) {
    route.get("/", pages::index);
    route.redirect("/home", "/");
    route.get("/hunts/{hunt}", hunts::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });
    route.delete("/logout", sessions::destroy);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        route.post("/hunts/{hunt}/adventures", hunts::adventures::store);
        route.get("/adventures/{adventure}", adventures::show);
        route.post(
            "/adventures/{adventure}/check_location",
            adventures::location_checks::store,
        );
        route.post("/adventures/{adventure}/claim_clue", adventures::claims::store);
        route.post("/adventures/{adventure}/force_claim", adventures::forced_claims::store);
        route.post("/adventures/{adventure}/increment_hint_usage", adventures::hints::store);
        route.delete("/adventures/{adventure}/abandon", adventures::abandonments::store);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
