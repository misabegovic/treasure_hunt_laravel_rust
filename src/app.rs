use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, Robots};
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::conference::Conference;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_head(|head, config| {
            let conference = config.section::<Conference>();
            head.defaults(
                Head::new()
                    .title_template(format!("%s · {}", conference.name))
                    .description(format!(
                        "Hunt for treasure across {}: GPS-verified clues for {} attendees.",
                        conference.city, conference.name
                    ))
                    .theme_color(&conference.theme_color)
                    .manifest("/manifest.webmanifest")
                    .icon(Icon::new("/icon.png?v=2"))
                    .apple_touch_icon(Icon::new("/icon.png?v=2")),
            );
            head.errors(Head::new().robots([Robots::NoIndex, Robots::NoFollow]));
        })
        .with_errors(|errors, _| {
            // CSRF runs before Inertia, so send an expired form back to its page with a notice...
            errors.respond(|response, _error, request| {
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                        .into_response();
                }
                response
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
