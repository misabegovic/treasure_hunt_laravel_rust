use laravel::auth::policy;

use crate::models::User;

/// Abilities that aren't about one record.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn access(user: &User) -> bool {
        user.admin
    }
}
