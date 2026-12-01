use laravel::auth::{Access, policy};
use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Clue, Hunt, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AdventureStatus {
    #[default]
    InProgress,
    Completed,
    Abandoned,
}

#[model]
pub struct Adventure {
    pub id: i64,
    pub user_id: i64,
    pub hunt_id: i64,
    #[default]
    pub status: AdventureStatus,
    pub current_clue_id: Option<i64>,
    #[default]
    pub solved_clue_ids: Json<Vec<i64>>,
    #[default]
    pub revealed_hints: Json<Vec<String>>,
    #[default]
    pub hints_used: i32,
    pub last_hint_revealed_at: Option<Timestamp>,
    #[serde(skip)]
    pub current_clue_claim_token: Option<String>,
    pub current_clue_claim_token_expires_at: Option<Timestamp>,
    pub last_check_at: Option<Timestamp>,
    pub last_check_lat: Option<f64>,
    pub last_check_long: Option<f64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub hunt: BelongsTo<Hunt>,
    #[belongs_to]
    pub current_clue: BelongsTo<Option<Clue>>,
}

impl Adventure {
    pub fn is_active() -> Condition {
        Adventure::status.eq(AdventureStatus::InProgress)
    }

    pub fn is_in_progress(&self) -> bool {
        self.status == AdventureStatus::InProgress
    }

    pub fn is_completed(&self) -> bool {
        self.status == AdventureStatus::Completed
    }

    pub fn solved_count(&self) -> usize {
        self.solved_clue_ids.len()
    }

    pub fn has_solved(&self, clue_id: i64) -> bool {
        self.solved_clue_ids.contains(&clue_id)
    }

    /// The first clue of the hunt (in play order) that isn't solved yet...
    pub fn next_clue_id(clue_ids: &[i64], solved: &[i64]) -> Option<i64> {
        clue_ids.iter().copied().find(|id| !solved.contains(id))
    }

    pub async fn all_clues_solved(&self) -> laravel::Result<bool> {
        let total = Clue::query().filter(Clue::hunt_id.eq(self.hunt_id)).count().await?;

        Ok(total > 0 && self.solved_count() as u64 >= total)
    }

    /// Points an in-progress adventure without a current clue at the next unsolved one.
    /// Returns whether the adventure now has a current clue.
    pub async fn ensure_current_clue(&mut self) -> laravel::Result<bool> {
        if self.current_clue_id.is_some() {
            return Ok(true);
        }
        if !self.is_in_progress() {
            return Ok(false);
        }

        let clue_ids = hunt_clue_ids(self.hunt_id).await?;
        let Some(next) = Self::next_clue_id(&clue_ids, &self.solved_clue_ids) else {
            return Ok(false);
        };

        update!(self { current_clue_id: next }).await?;

        Ok(true)
    }

    /// Marks the current clue solved and moves on, completing the adventure after the last clue.
    pub async fn solve_current_clue(&mut self) -> laravel::Result<bool> {
        let Some(clue_id) = self.current_clue_id else {
            return Ok(false);
        };

        let mut solved = self.solved_clue_ids.0.clone();
        if !solved.contains(&clue_id) {
            solved.push(clue_id);
        }

        self.advance_to(solved).await?;

        Ok(true)
    }

    /// Stores a new set of solved clues and moves to the next unsolved clue, or completes...
    pub async fn advance_to(&mut self, solved: Vec<i64>) -> laravel::Result<()> {
        let clue_ids = hunt_clue_ids(self.hunt_id).await?;
        let next = Self::next_clue_id(&clue_ids, &solved);
        let status = match next {
            Some(_) => self.status,
            None => AdventureStatus::Completed,
        };

        update!(self {
            solved_clue_ids: Json(solved),
            current_clue_id: next,
            status
        })
        .await?;

        Ok(())
    }
}

async fn hunt_clue_ids(hunt_id: i64) -> laravel::Result<Vec<i64>> {
    Clue::query()
        .filter(Clue::hunt_id.eq(hunt_id))
        .order_by(Clue::id)
        .pluck(Clue::id)
        .await
}

pub struct AdventurePolicy;

#[policy]
impl AdventurePolicy {
    fn before(user: &User) -> Option<bool> {
        user.admin.then_some(true)
    }

    /// Players see only their own adventures; another player's answers 404, as if it didn't exist.
    pub fn view(user: &User, adventure: &Adventure) -> Access {
        AdventurePolicy::owned(user, adventure)
    }

    pub fn play(user: &User, adventure: &Adventure) -> Access {
        AdventurePolicy::owned(user, adventure)
    }

    /// Only admins (granted by `before`) may claim a clue without being at the location.
    pub fn force_claim(_user: &User, _adventure: &Adventure) -> bool {
        false
    }
}

impl AdventurePolicy {
    fn owned(user: &User, adventure: &Adventure) -> Access {
        if adventure.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Adventure)]
pub struct AdventureFactory;

impl AdventureFactory {
    fn definition(_: &mut laravel::model::Faker) -> impl IntoCreate<Adventure> {
        create!(Adventure {
            user: User::factory(),
            hunt: Hunt::factory(),
        })
    }
}
