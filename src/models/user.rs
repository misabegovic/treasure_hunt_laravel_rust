use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Adventure, Team};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub admin: bool,
    pub flagged_at: Option<Timestamp>,
    pub flag_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub adventures: HasMany<Adventure>,
    #[belongs_to_many(table = "team_memberships")]
    pub teams: BelongsToMany<Team>,
}

impl User {
    pub fn display_name(&self) -> String {
        match self.first_name.as_deref().filter(|name| !name.trim().is_empty()) {
            Some(first) => [Some(first), self.last_name.as_deref()]
                .into_iter()
                .flatten()
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
            None => self.email.split('@').next().unwrap_or_default().to_owned(),
        }
    }

    pub fn is_flagged(&self) -> bool {
        self.flagged_at.is_some()
    }

    pub async fn team(&self) -> laravel::Result<Option<Team>> {
        self.teams().query().first().await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            email: fake.unique().email(),
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.admin(true))
    }
}
