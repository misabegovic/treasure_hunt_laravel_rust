//! The two hunts that ran at RubyConf Austria 2026 in Vienna (39 stops, hand-validated coordinates
//! and radii). The data in `examples/rubyconf-austria/hunts.json` is exported from the Rails app's
//! `examples/rubyconf-austria/seeds.rb`. Safe to re-run: records are matched by their natural keys.

use laravel::db::{Json, seeder};
use laravel::model::{Fill, create, update};
use serde::Deserialize;

use crate::models::{Clue, Difficulty, Hunt, HuntStatus, HuntType, Location, VerificationState};

const DATA: &str = include_str!("../../examples/rubyconf-austria/hunts.json");

#[derive(Deserialize)]
struct Example {
    hunts: Vec<HuntSeed>,
    locations: Vec<LocationSeed>,
    clues: Vec<ClueSeed>,
}

#[derive(Deserialize, Fill)]
#[fills(Hunt)]
struct HuntSeed {
    name: String,
    description: Option<String>,
    status: HuntStatus,
    difficulty: Difficulty,
    hunt_type: HuntType,
    language: String,
    completion_message: Option<String>,
    estimated_duration_min: Option<i32>,
    treasure_location: Option<String>,
    treasure_access_code: Option<String>,
    treasure_hint: Option<String>,
}

#[derive(Deserialize, Fill)]
#[fills(Location)]
struct LocationSeed {
    name: String,
    city: String,
    country: String,
    lat: f64,
    long: f64,
    description: Option<String>,
    reasoning: Option<String>,
    difficulty: Difficulty,
    unlock_radius: Option<i32>,
    verification_state: VerificationState,
}

#[derive(Deserialize, Fill)]
#[fills(Clue)]
struct ClueSeed {
    #[fill(skip)]
    hunt: String,
    #[fill(skip)]
    location: String,
    #[fill(skip)]
    city: String,
    title: Option<String>,
    riddle: Option<String>,
    description: Option<String>,
    difficulty: Difficulty,
    hints: Json<Vec<String>>,
    fun_fact: Option<String>,
    reasoning: Option<String>,
    sequence_number: Option<i32>,
    story_bridge: Option<String>,
    bonus_task: Option<String>,
    image_url: Option<String>,
    proximity_feedback: bool,
}

#[seeder(without_events)]
pub async fn rubyconf_austria() -> laravel::Result<()> {
    let example: Example = serde_json::from_str(DATA)?;

    for seed in example.hunts {
        match Hunt::first_where(Hunt::name.eq(&seed.name)).await? {
            Some(mut hunt) => update!(hunt { ..seed }).await?,
            None => {
                create!(Hunt { ..seed }).await?;
            }
        }
    }

    for seed in example.locations {
        let existing = Location::first_where(Location::name.eq(&seed.name) & Location::city.eq(&seed.city)).await?;
        match existing {
            Some(mut location) => update!(location { ..seed }).await?,
            None => {
                create!(Location { ..seed }).await?;
            }
        }
    }

    for seed in example.clues {
        let hunt = Hunt::query().filter(Hunt::name.eq(&seed.hunt)).first_or_fail().await?;
        let location = Location::query()
            .filter(Location::name.eq(&seed.location) & Location::city.eq(&seed.city))
            .first_or_fail()
            .await?;

        let existing = Clue::first_where(Clue::hunt_id.eq(hunt.id) & Clue::location_id.eq(location.id)).await?;
        match existing {
            Some(mut clue) => update!(clue { ..seed }).await?,
            None => {
                create!(Clue {
                    hunt: &hunt,
                    location: &location,
                    ..seed
                })
                .await?;
            }
        }
    }

    Ok(())
}
