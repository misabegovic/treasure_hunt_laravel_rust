use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{adventures, dashboard, hunts, leaderboard, manifests, pages, sessions, team};
use crate::http::middleware::require_admin;
use crate::routes::admin;

pub fn routes(route: &mut Router) {
    route.get("/", pages::index);
    route.get("/manifest.webmanifest", manifests::show);
    route.get("/leaderboard", leaderboard::index);
    resource!(hunts::{show});

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.delete("/logout", sessions::destroy);
        route.get("/dashboard", dashboard::show);

        resource!(hunts::adventures::{store});
        route.get("/hunts/{hunt}/treasure-image", hunts::treasure_image::show);

        resource!(adventures::{show});
        resource!(adventures::location_checks::{store});
        resource!(adventures::claims::{store});
        resource!(adventures::forced_claims::{store});
        resource!(adventures::hints::{store});
        resource!(adventures::abandonments::{store});

        resource!(team::{show, create, store}).single();
        route.prefix("/team").group(|route| {
            use crate::http::handlers::team::{invite_code, membership};

            resource!(membership::{store, destroy}).single();
            resource!(invite_code::{update}).single();
        });
    });

    route
        .prefix("/admin")
        .middleware((Authenticate, require_admin))
        .group(admin::routes);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
