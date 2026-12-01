use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError};
use serde::Serialize;
use serde_json::json;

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

/// The import form; after an import it also shows each generated password (once, as flash data).
pub async fn create() -> Page {
    head::merge(Head::new().title("Bulk Import Attendees"));
    inertia::render("Admin/Attendees/Import", ())
}

/// Registers every pasted email address with a generated password.
pub async fn store(Valid(input): Valid<Import>) -> laravel::Result<Redirect> {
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

    inertia::flash("import", json!({ "created": created, "failed": failed }))?;

    Ok(redirect!(create))
}
