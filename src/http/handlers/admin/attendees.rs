use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::User;

pub const PASSWORD_LENGTH: usize = 10;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct AttendeeForm {
    first_name: Option<String>,
    last_name: Option<String>,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
}

#[derive(Serialize)]
struct Attendee {
    #[serde(flatten)]
    user: User,
    adventures: u64,
}

pub async fn index() -> laravel::Result<View> {
    let users = User::query()
        .filter(User::admin.eq(false))
        .with_count(User::adventures)
        .order_by(User::created_at.desc())
        .get()
        .await?;
    let attendees: Vec<Attendee> = users
        .into_iter()
        .map(|user| Attendee {
            adventures: user.adventures.count(),
            user,
        })
        .collect();

    Ok(view("admin.attendees.index", data! { attendees }))
}

pub async fn create() -> View {
    view("admin.attendees.create", ())
}

/// Registers an attendee with a generated password, shown once to the admin.
pub async fn store(Valid(input): Valid<AttendeeForm>) -> laravel::Result<Redirect> {
    let password = laravel::str::random(PASSWORD_LENGTH);
    let user = create!(User {
        password: &password,
        ..input
    })
    .await?;

    Ok(redirect!(index).with(
        "notice",
        format!("Attendee {} created. Password: {password}", user.email),
    ))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let user = User::find_or_fail(id).await?;

    if user.admin {
        return Ok(redirect!(index).with("alert", "Cannot delete admin users."));
    }

    user.delete().await?;

    Ok(redirect!(index).with("notice", "Attendee removed.").status(303))
}
