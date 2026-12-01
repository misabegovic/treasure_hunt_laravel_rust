use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use serde_json::json;

use crate::http::handlers::admin::{difficulties, hunt_statuses, hunt_types};
use crate::models::{Clue, Difficulty, Hunt, HuntStatus, HuntType};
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

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Hunts"));
    let hunts = Hunt::query().order_by(Hunt::created_at.desc()).get().await?;

    Ok(inertia::render("Admin/Hunts/Index", props! { hunts }))
}

pub async fn show(hunt: Hunt) -> laravel::Result<Page> {
    head::merge(Head::new().title(&hunt.name));
    let clues: Vec<_> = Clue::query()
        .filter(Clue::hunt_id.eq(hunt.id))
        .with(Clue::location)
        .order_by(Clue::id)
        .get()
        .await?
        .into_iter()
        .map(|clue| {
            json!({
                "id": clue.id,
                "difficulty": clue.difficulty,
                "text": clue.prompt(),
                "location": { "id": clue.location.id, "name": clue.location.name },
            })
        })
        .collect();

    Ok(inertia::render("Admin/Hunts/Show", props! { hunt, clues }))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New Hunt"));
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
    inertia::flash("notice", "Hunt was successfully created.")?;

    Ok(redirect!(show, &hunt))
}

pub async fn edit(hunt: Hunt) -> Page {
    head::merge(Head::new().title(format!("Edit {}", hunt.name)));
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
    inertia::flash("notice", "Hunt was successfully updated.")?;

    Ok(redirect!(show, &hunt))
}

pub async fn destroy(hunt: Hunt) -> laravel::Result<Redirect> {
    let image = hunt.treasure_image_path.clone();
    hunt.delete().await?;
    if let Some(path) = image {
        storage::delete(&path).await?;
    }
    inertia::flash("notice", "Hunt was successfully deleted.")?;

    Ok(redirect!(index))
}

fn form(hunt: Option<Hunt>) -> Page {
    inertia::render(
        "Admin/Hunts/Form",
        props! {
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
