use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::admin::difficulties;
use crate::models::{Difficulty, Location};
use crate::support::split_list;

#[laravel::input(fills = Location)]
#[validate(authenticated)]
pub struct LocationForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, between(-90.0, 90.0))]
    lat: f64,
    #[validate(required, between(-180.0, 180.0))]
    long: f64,
    #[validate(required, max_length(255))]
    country: String,
    #[validate(required, max_length(255))]
    city: String,
    difficulty: Difficulty,
    #[validate(min_value(1))]
    unlock_radius: Option<i32>,
    description: Option<String>,
    reasoning: Option<String>,
    #[fill(skip)]
    tag_list: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let locations = Location::query().order_by(Location::created_at.desc()).get().await?;

    Ok(view("admin.locations.index", data! { locations }))
}

pub async fn show(location: Location) -> View {
    view("admin.locations.show", data! { location })
}

pub async fn create() -> View {
    view(
        "admin.locations.form",
        data! { location => None::<Location>, difficulties => difficulties() },
    )
}

pub async fn store(Valid(input): Valid<LocationForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    let location = create!(Location { tags, ..input }).await?;

    Ok(redirect!(show, &location).with("notice", "Location was successfully created."))
}

pub async fn edit(location: Location) -> View {
    view(
        "admin.locations.form",
        data! { location => Some(location), difficulties => difficulties() },
    )
}

pub async fn update(mut location: Location, Valid(input): Valid<LocationForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    update!(location { tags, ..input }).await?;

    Ok(redirect!(show, &location).with("notice", "Location was successfully updated."))
}

pub async fn destroy(location: Location) -> laravel::Result<Redirect> {
    location.delete().await?;

    Ok(redirect!(index)
        .with("notice", "Location was successfully deleted.")
        .status(303))
}
