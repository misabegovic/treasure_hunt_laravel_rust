use laravel::db::{Condition, Json};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Adventure, Clue, Difficulty};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HuntStatus {
    #[default]
    Draft,
    Approved,
    Archived,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HuntType {
    #[default]
    ForFun,
    Reward,
}

#[model]
pub struct Hunt {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: HuntStatus,
    #[default]
    pub difficulty: Difficulty,
    #[default]
    pub hunt_type: HuntType,
    #[default]
    pub language: String,
    pub theme: Option<String>,
    pub estimated_duration_min: Option<i32>,
    pub total_distance_meters: Option<i32>,
    pub center_lat: Option<f64>,
    pub center_lng: Option<f64>,
    pub completion_message: Option<String>,
    pub treasure_location: Option<String>,
    pub treasure_access_code: Option<String>,
    pub treasure_hint: Option<String>,
    pub treasure_image_path: Option<String>,
    pub treasure_claimed_at: Option<Timestamp>,
    pub treasure_claimed_by: Option<String>,
    #[default]
    pub tags: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub clues: HasMany<Clue>,
    #[has_many]
    pub adventures: HasMany<Adventure>,
}

impl Hunt {
    pub fn is_approved() -> Condition {
        Hunt::status.eq(HuntStatus::Approved)
    }

    /// Approved hunts that have at least one clue, the ones players can actually start...
    pub fn is_playable() -> Condition {
        Hunt::is_approved() & Hunt::id.is_in(Clue::query().select_column(Clue::hunt_id))
    }

    pub fn has_treasure(&self) -> bool {
        self.treasure_location
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty())
    }

    pub fn is_treasure_claimed(&self) -> bool {
        self.treasure_claimed_at.is_some()
    }

    /// Clue ids in play order. Clues are played in creation (id) order, as in the Rails app...
    pub async fn clue_ids(&self) -> laravel::Result<Vec<i64>> {
        self.clues().order_by(Clue::id).pluck(Clue::id).await
    }
}

#[factory(Hunt)]
pub struct HuntFactory;

impl HuntFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Hunt> {
        create!(Hunt {
            name: fake.unique().company(),
            description: fake.sentence(),
        })
    }

    pub fn approved(self) -> Self {
        self.state(|hunt, _| hunt.status(HuntStatus::Approved))
    }

    pub fn with_treasure(self) -> Self {
        self.state(|hunt, _| {
            hunt.treasure_location("Behind the registration desk")
                .treasure_access_code("RUBY-42")
                .treasure_hint("Look for the red chest")
        })
    }
}
