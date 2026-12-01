use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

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

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Locations"));
    let locations = Location::query().order_by(Location::created_at.desc()).get().await?;

    Ok(inertia::render("Admin/Locations/Index", props! { locations }))
}

pub async fn show(location: Location) -> Page {
    head::merge(Head::new().title(&location.name));
    inertia::render("Admin/Locations/Show", props! { location })
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New Location"));
    inertia::render(
        "Admin/Locations/Form",
        props! { location => None::<Location>, difficulties => difficulties() },
    )
}

pub async fn store(Valid(input): Valid<LocationForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    let location = create!(Location { tags, ..input }).await?;
    inertia::flash("notice", "Location was successfully created.")?;

    Ok(redirect!(show, &location))
}

pub async fn edit(location: Location) -> Page {
    head::merge(Head::new().title(format!("Edit {}", location.name)));
    inertia::render(
        "Admin/Locations/Form",
        props! { location => Some(location), difficulties => difficulties() },
    )
}

pub async fn update(mut location: Location, Valid(input): Valid<LocationForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    update!(location { tags, ..input }).await?;
    inertia::flash("notice", "Location was successfully updated.")?;

    Ok(redirect!(show, &location))
}

pub async fn destroy(location: Location) -> laravel::Result<Redirect> {
    location.delete().await?;
    inertia::flash("notice", "Location was successfully deleted.")?;

    Ok(redirect!(index))
}
