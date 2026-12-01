use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::conference::Conference;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let team = match &user {
            Some(user) => user.team().await?,
            None => None,
        };

        Ok(props! {
            auth => json!({
                "user": user.as_ref().map(|user| json!({
                    "id": user.id,
                    "name": user.display_name(),
                    "email": user.email,
                    "admin": user.admin,
                })),
                "team": team.as_ref().map(|team| json!({ "id": team.id, "name": team.name })),
            }),
            conference => laravel::config().section::<Conference>().clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
