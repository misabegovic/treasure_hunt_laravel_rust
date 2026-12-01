use laravel::auth::Authenticated;
use laravel::storage::{self, FileResponse};

use crate::models::{Adventure, AdventureStatus, Hunt, User};

/// The treasure photo, for admins and for players whose team finished the hunt.
pub async fn show(Authenticated(user): Authenticated<User>, hunt: Hunt) -> laravel::Result<FileResponse> {
    let Some(path) = hunt.treasure_image_path.as_deref() else {
        return Err(laravel::abort(404));
    };

    if !user.admin && !has_finished(&user, &hunt).await? {
        return Err(laravel::abort(404));
    }

    storage::response(path)
}

async fn has_finished(user: &User, hunt: &Hunt) -> laravel::Result<bool> {
    let mut player_ids = vec![user.id];
    if let Some(team) = user.team().await? {
        player_ids = team.members().query().pluck(User::id).await?;
    }

    Adventure::query()
        .filter(Adventure::user_id.is_in(player_ids) & Adventure::hunt_id.eq(hunt.id))
        .filter(Adventure::status.eq(AdventureStatus::Completed))
        .exists()
        .await
}
