use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    adventures, dashboard, hunts, leaderboard, manifests, pages, sessions, stats, team_invite_codes, team_memberships,
    teams,
};
use crate::http::middleware::require_admin;
use crate::routes::admin;

pub fn routes(route: &mut Router) {
    route.get("/", pages::index);
    route.redirect("/home", "/");
    route.get("/hunts/{hunt}", hunts::show);
    route.get("/leaderboard", leaderboard::index);
    route.get("/stats", stats::index);
    route.get("/stats.json", stats::index);
    route.get("/manifest", manifests::show);
    route.get("/manifest.json", manifests::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });
    route.delete("/logout", sessions::destroy);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        route.get("/team", teams::show);
        route.get("/team/new", teams::create);
        route.post("/team", teams::store);
        route.post("/team/join", team_memberships::store);
        route.delete("/team/leave", team_memberships::destroy);
        route.post("/team/regenerate_code", team_invite_codes::store);

        route.get("/hunts/{hunt}/treasure_image", hunts::treasure_images::show);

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
        .prefix("/admin")
        .middleware((Authenticate, require_admin))
        .group(admin::routes);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
