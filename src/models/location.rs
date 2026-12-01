use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::actions::distance;
use crate::models::{Clue, Difficulty};

pub const DEFAULT_UNLOCK_RADIUS: i32 = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum VerificationState {
    #[default]
    AiGenerated,
    AutoVerified,
    HumanVerified,
}

#[model]
pub struct Location {
    pub id: i64,
    pub name: String,
    pub city: String,
    pub country: String,
    pub lat: f64,
    pub long: f64,
    pub description: Option<String>,
    pub reasoning: Option<String>,
    #[default]
    pub difficulty: Difficulty,
    pub unlock_radius: Option<i32>,
    pub avg_player_lat: Option<f64>,
    pub avg_player_lng: Option<f64>,
    #[default]
    pub confidence_score: f64,
    #[default]
    pub usage_count: i32,
    #[default]
    pub verification_state: VerificationState,
    #[default]
    pub tags: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub clues: HasMany<Clue>,
}

impl Location {
    pub fn radius(&self) -> i32 {
        self.unlock_radius.unwrap_or(DEFAULT_UNLOCK_RADIUS)
    }

    pub fn is_within_radius(&self, lat: f64, long: f64) -> bool {
        distance::haversine(lat, long, self.lat, self.long) <= f64::from(self.radius())
    }

    /// Refines the location from successful claims: a rolling 80/20 average of where players stood...
    pub async fn record_player_claim(&mut self, lat: f64, long: f64) -> laravel::Result<()> {
        let usage_count = self.usage_count + 1;

        let (avg_lat, avg_lng) = match (self.avg_player_lat, self.avg_player_lng) {
            (Some(avg_lat), Some(avg_lng)) => (avg_lat * 0.8 + lat * 0.2, avg_lng * 0.8 + long * 0.2),
            _ => {
                update!(self {
                    usage_count,
                    avg_player_lat: lat,
                    avg_player_lng: long
                })
                .await?;
                return Ok(());
            }
        };

        let mut confidence_score = self.confidence_score;
        if usage_count >= 5 && confidence_score < 0.9 {
            confidence_score = (confidence_score + 0.05).min(0.95);
        }

        let mut verification_state = self.verification_state;
        if usage_count >= 10 && verification_state == VerificationState::AiGenerated {
            verification_state = VerificationState::AutoVerified;
        }

        update!(self {
            usage_count,
            avg_player_lat: avg_lat,
            avg_player_lng: avg_lng,
            confidence_score,
            verification_state,
        })
        .await?;

        Ok(())
    }
}

#[factory(Location)]
pub struct LocationFactory;

impl LocationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Location> {
        create!(Location {
            name: fake.words(3),
            city: "Vienna",
            country: "Austria",
            lat: 48.2082,
            long: 16.3738,
            unlock_radius: 50,
        })
    }

    pub fn at(self, lat: f64, long: f64) -> Self {
        self.state(move |location, _| location.lat(lat).long(long))
    }
}
