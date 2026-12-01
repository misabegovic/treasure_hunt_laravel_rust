use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};
use laravel::view::View;
use serde::Serialize;

use crate::http::handlers::admin::attendees::PASSWORD_LENGTH;
use crate::models::User;
use crate::support::split_emails;

#[laravel::input]
#[validate(authenticated)]
pub struct Import {
    #[validate(required)]
    emails: String,
}

#[derive(Validate)]
struct ImportedEmail {
    #[validate(required, email, unique(User::email))]
    email: String,
}

#[derive(Serialize)]
struct Created {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct Failed {
    email: String,
    errors: Vec<String>,
}

pub async fn create() -> View {
    view("admin.attendees.import", ())
}

/// Registers every pasted email address, reporting each generated password (shown only once).
pub async fn store(Valid(input): Valid<Import>) -> laravel::Result<View> {
    let mut created = Vec::new();
    let mut failed = Vec::new();

    for email in split_emails(&input.emails) {
        let candidate = ImportedEmail {
            email: email.to_lowercase(),
        };
        match candidate.validate().await {
            Ok(()) => {
                let password = laravel::str::random(PASSWORD_LENGTH);
                let user = create!(User {
                    email: &candidate.email,
                    password: &password
                })
                .await?;
                created.push(Created {
                    email: user.email,
                    password,
                });
            }
            Err(ValidationError::Invalid(errors)) => failed.push(Failed {
                email,
                errors: errors
                    .errors()
                    .values()
                    .flat_map(|messages| messages.iter().cloned())
                    .collect(),
            }),
            Err(ValidationError::Failed(error)) => return Err(error),
        }
    }

    Ok(view("admin.attendees.import_results", data! { created, failed }))
}
