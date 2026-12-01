use laravel::db::Json;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::view::View;

use crate::http::handlers::admin::{difficulties, hunt_statuses, hunt_types};
use crate::models::{Clue, Difficulty, Hunt, HuntStatus, HuntType, Location};
use crate::support::split_list;

pub const TREASURE_IMAGE_DIRECTORY: &str = "treasure-images";

#[laravel::input(fills = Hunt)]
#[validate(authenticated)]
pub struct HuntForm {
    #[validate(required, max_length(255))]
    name: String,
    description: Option<String>,
    status: HuntStatus,
    difficulty: Difficulty,
    hunt_type: HuntType,
    #[validate(required, max_length(10))]
    language: String,
    #[validate(min_value(1))]
    estimated_duration_min: Option<i32>,
    completion_message: Option<String>,
    treasure_location: Option<String>,
    treasure_access_code: Option<String>,
    treasure_hint: Option<String>,
    #[fill(skip)]
    tag_list: Option<String>,
    #[fill(skip)]
    #[validate(image, max_kilobytes(5120))]
    treasure_image: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<View> {
    let hunts = Hunt::query().order_by(Hunt::created_at.desc()).get().await?;

    Ok(view("admin.hunts.index", data! { hunts }))
}

pub async fn show(hunt: Hunt) -> laravel::Result<View> {
    let clues = Clue::query()
        .filter(Clue::hunt_id.eq(hunt.id))
        .with(Clue::location)
        .order_by(Clue::id)
        .get()
        .await?;
    let locations: Vec<Location> = clues.iter().map(|clue| (*clue.location).clone()).collect();

    Ok(view("admin.hunts.show", data! { hunt, clues, locations }))
}

pub async fn create() -> View {
    form(None)
}

pub async fn store(Valid(input): Valid<HuntForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    let image = store_image(input.treasure_image.as_ref()).await?;
    let mut hunt = create!(Hunt { tags, ..&input }).await?;
    if let Some(path) = image {
        update!(hunt {
            treasure_image_path: path
        })
        .await?;
    }

    Ok(redirect!(show, &hunt).with("notice", "Hunt was successfully created."))
}

pub async fn edit(hunt: Hunt) -> View {
    form(Some(hunt))
}

pub async fn update(mut hunt: Hunt, Valid(input): Valid<HuntForm>) -> laravel::Result<Redirect> {
    let tags = Json(split_list(input.tag_list.as_deref()));
    update!(hunt { tags, ..&input }).await?;

    if let Some(path) = store_image(input.treasure_image.as_ref()).await? {
        if let Some(old) = hunt.treasure_image_path.clone() {
            storage::delete(&old).await?;
        }
        update!(hunt {
            treasure_image_path: path
        })
        .await?;
    }

    Ok(redirect!(show, &hunt).with("notice", "Hunt was successfully updated."))
}

pub async fn destroy(hunt: Hunt) -> laravel::Result<Redirect> {
    let image = hunt.treasure_image_path.clone();
    hunt.delete().await?;
    if let Some(path) = image {
        storage::delete(&path).await?;
    }

    Ok(redirect!(index)
        .with("notice", "Hunt was successfully deleted.")
        .status(303))
}

fn form(hunt: Option<Hunt>) -> View {
    view(
        "admin.hunts.form",
        data! {
            hunt,
            statuses => hunt_statuses(),
            difficulties => difficulties(),
            hunt_types => hunt_types(),
        },
    )
}

async fn store_image(image: Option<&UploadedFile>) -> laravel::Result<Option<String>> {
    match image {
        Some(image) => Ok(Some(image.store(TREASURE_IMAGE_DIRECTORY).await?)),
        None => Ok(None),
    }
}
