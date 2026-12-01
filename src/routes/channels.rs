use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Adventure, AdventurePolicy, User};

pub fn routes(channel: &mut Channels) {
    channel.private("adventures.{adventure}", adventure);
    channel.private("teams.{team}", team);
}

async fn adventure(adventure: Adventure, user: Authenticated<User>) -> laravel::Result<bool> {
    user.can(AdventurePolicy::view, &adventure).await
}

async fn team(Params(team_id): Params<i64>, user: Authenticated<User>) -> laravel::Result<bool> {
    Ok(user.team().await?.is_some_and(|team| team.id == team_id))
}
