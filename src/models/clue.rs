use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Difficulty, Hunt, Location};

#[model]
pub struct Clue {
    pub id: i64,
    pub hunt_id: i64,
    pub location_id: i64,
    pub sequence_number: Option<i32>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub riddle: Option<String>,
    #[default]
    pub difficulty: Difficulty,
    #[default]
    pub hints: Json<Vec<String>>,
    pub fun_fact: Option<String>,
    pub story_bridge: Option<String>,
    pub bonus_task: Option<String>,
    pub image_url: Option<String>,
    pub reasoning: Option<String>,
    #[default]
    pub proximity_feedback: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub hunt: BelongsTo<Hunt>,
    #[belongs_to]
    pub location: BelongsTo<Location>,
}

impl Clue {
    /// The text a player reads: the riddle, falling back to the description...
    pub fn prompt(&self) -> Option<&str> {
        [self.riddle.as_deref(), self.description.as_deref()]
            .into_iter()
            .flatten()
            .find(|text| !text.trim().is_empty())
    }
}

#[factory(Clue)]
pub struct ClueFactory;

impl ClueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Clue> {
        create!(Clue {
            hunt: Hunt::factory(),
            location: Location::factory(),
            title: fake.words(3),
            riddle: fake.sentence(),
        })
    }

    pub fn with_hints(self, hints: &[&str]) -> Self {
        let hints = Json(hints.iter().map(|hint| (*hint).to_owned()).collect::<Vec<_>>());
        self.state(move |clue, _| clue.hints(&hints))
    }
}
