pub mod attendee_flags;
pub mod attendee_imports;
pub mod attendees;
pub mod clues;
pub mod dashboard;
pub mod hunts;
pub mod locations;
pub mod teams;
pub mod treasure_claims;

use serde::Serialize;

use crate::models::{Difficulty, HuntStatus, HuntType};

/// A `<select>` option: the submitted value and the label shown...
#[derive(Serialize)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

impl Choice {
    pub fn new(value: impl ToString, label: impl Into<String>) -> Self {
        Self {
            value: value.to_string(),
            label: label.into(),
        }
    }
}

pub fn choices<T: Serialize>(variants: &[T]) -> Vec<Choice> {
    variants
        .iter()
        .map(|variant| {
            let value = serde_json::to_value(variant)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default();
            let label = {
                let text = value.replace('_', " ");
                let mut chars = text.chars();
                chars
                    .next()
                    .map(|c| c.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            };
            Choice { value, label }
        })
        .collect()
}

pub fn difficulties() -> Vec<Choice> {
    choices(&Difficulty::ALL)
}

pub fn hunt_statuses() -> Vec<Choice> {
    choices(&[HuntStatus::Draft, HuntStatus::Approved, HuntStatus::Archived])
}

pub fn hunt_types() -> Vec<Choice> {
    choices(&[HuntType::ForFun, HuntType::Reward])
}
