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
                environment.add_filter("humanize", humanize);
                environment.add_filter("truncate", truncate);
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

/// `{{ "in_progress"|humanize }}` renders "In progress", like Rails' `humanize`...
fn humanize(text: String) -> String {
    let text = text.replace('_', " ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => text,
    }
}

/// `{{ text|truncate(50) }}` shortens text to at most 50 characters, ending in "...", like Rails' `truncate`...
fn truncate(text: String, length: usize) -> String {
    if text.chars().count() <= length {
        return text;
    }

    let kept: String = text.chars().take(length.saturating_sub(3)).collect();
    format!("{kept}...")
}

pub fn create() -> Application {
    configure().create()
}
