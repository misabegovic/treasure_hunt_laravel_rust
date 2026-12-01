mod handle_inertia_requests;

use laravel::http::{Next, Request, Response, middleware};

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::policies::AdminPolicy;

/// Guards the admin area with `AdminPolicy::access`.
#[middleware]
pub async fn require_admin(request: Request, next: Next) -> laravel::Result<Response> {
    request.authorize(AdminPolicy::access, ()).await?;

    Ok(next.run(request).await)
}
