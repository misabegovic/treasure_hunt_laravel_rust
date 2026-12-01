use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Adventure, AdventureStatus, User};

#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub invite_code: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "team_memberships")]
    pub members: BelongsToMany<User>,
}

impl Team {
    pub fn generate_invite_code() -> String {
        laravel::str::random(6).to_uppercase()
    }

    /// Whether any member finished a hunt; such a team is locked so nobody leaks the treasure...
    pub async fn has_completed_adventures(&self) -> laravel::Result<bool> {
        let member_ids = self.members().query().pluck(User::id).await?;

        Adventure::query()
            .filter(Adventure::user_id.is_in(member_ids))
            .filter(Adventure::status.eq(AdventureStatus::Completed))
            .exists()
            .await
    }

    /// A team with this name, ignoring case, since names are unique regardless of case...
    pub async fn named(name: &str) -> laravel::Result<Option<Team>> {
        Team::query()
            .filter(laravel::db::raw!("lower(name) = lower({name})"))
            .first()
            .await
    }

    pub fn initial(&self) -> String {
        self.name
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }
}

#[model]
pub struct TeamMembership {
    pub id: i64,
    pub team_id: i64,
    pub user_id: i64,
    // Optional because `members().attach(..)` writes join rows without timestamps...
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Team> {
        create!(Team {
            name: fake.unique().slug(),
            invite_code: fake.unique().alphanumeric(6).to_uppercase(),
        })
    }
}
