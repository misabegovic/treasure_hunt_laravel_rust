use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Hunt, HuntPolicy, User};

/// The treasure photo, for admins and for players whose team finished the hunt.
pub async fn show(Authenticated(user): Authenticated<User>, hunt: Hunt) -> laravel::Result<FileResponse> {
    user.authorize(HuntPolicy::view_treasure, &hunt).await?;

    let Some(path) = hunt.treasure_image_path.as_deref() else {
        return Err(laravel::abort(404));
    };

    storage::response(path)
}
