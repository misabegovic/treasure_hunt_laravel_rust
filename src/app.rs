use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::config::conference::Conference;
use crate::http::middleware::share_current_user;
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
                web.append(share_current_user);
            });
        })
        .with_views(|views, config| {
            views.share("conference", config.section::<Conference>().clone());
            views.minijinja(|environment| {
                environment.add_filter("pluralize", pluralize);
                environment.add_filter("pad2", |n: i64| format!("{n:02}"));
            });
        })
}

/// `{{ 3|pluralize("clue") }}` renders "3 clues", like Rails' `pluralize`...
fn pluralize(count: i64, word: String) -> String {
    if count == 1 {
        format!("{count} {word}")
    } else {
        format!("{count} {word}s")
    }
}

pub fn create() -> Application {
    configure().create()
}
