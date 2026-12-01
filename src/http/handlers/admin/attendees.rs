use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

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
    id: i64,
    name: Option<String>,
    email: String,
    registered_at: laravel::time::Timestamp,
    adventures: u64,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Attendees"));
    let attendees: Vec<Attendee> = User::query()
        .filter(User::admin.eq(false))
        .with_count(User::adventures)
        .order_by(User::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|user| Attendee {
            id: user.id,
            name: user.first_name.as_ref().map(|_| user.display_name()),
            email: user.email.clone(),
            registered_at: user.created_at,
            adventures: user.adventures.count(),
        })
        .collect();

    Ok(inertia::render("Admin/Attendees/Index", props! { attendees }))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("Add Attendee"));
    inertia::render("Admin/Attendees/Create", ())
}

/// Registers an attendee with a generated password, shown once to the admin.
pub async fn store(Valid(input): Valid<AttendeeForm>) -> laravel::Result<Redirect> {
    let password = laravel::str::random(PASSWORD_LENGTH);
    let user = create!(User {
        password: &password,
        ..input
    })
    .await?;
    inertia::flash("credentials", json!({ "email": user.email, "password": password }))?;
    inertia::flash("notice", format!("Attendee {} created.", user.email))?;

    Ok(redirect!(index))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let user = User::find_or_fail(id).await?;

    if user.admin {
        inertia::flash("alert", "Cannot delete admin users.")?;
        return Ok(redirect!(index));
    }

    user.delete().await?;
    inertia::flash("notice", "Attendee removed.")?;

    Ok(redirect!(index))
}
