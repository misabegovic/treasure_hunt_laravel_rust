mod rubyconf_austria;

pub use rubyconf_austria::rubyconf_austria;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin123456".to_owned());

    User::first_or_create(
        User::email.eq("admin@treasurehunt.io"),
        create!(User {
            first_name: "Admin",
            password: &password,
            admin: true,
            ..
        }),
    )
    .await?;

    Ok(())
}
