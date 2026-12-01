use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::{Choice, difficulties};
use crate::models::{Clue, Difficulty, Hunt, Location};
use crate::support::split_list;

#[laravel::input(fills = Clue)]
#[validate(authenticated)]
pub struct ClueForm {
    #[validate(required, exists(Hunt::id))]
    hunt_id: i64,
    #[validate(required, exists(Location::id))]
    location_id: i64,
    title: Option<String>,
    riddle: Option<String>,
    difficulty: Difficulty,
    description: Option<String>,
    reasoning: Option<String>,
    fun_fact: Option<String>,
    #[fill(skip)]
    hints: Option<String>,
}

#[laravel::query]
pub struct ClueFilter {
    hunt_id: Option<i64>,
}

pub async fn index(Query(filter): Query<ClueFilter>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Clues"));
    let mut query = Clue::query()
        .with((Clue::hunt, Clue::location))
        .order_by(Clue::created_at.desc());
    if let Some(hunt_id) = filter.hunt_id {
        query = query.filter(Clue::hunt_id.eq(hunt_id));
    }
    let clues = query.get().await?;

    Ok(inertia::render("Admin/Clues/Index", props! { clues }))
}

pub async fn show(clue: Clue) -> laravel::Result<Page> {
    head::merge(Head::new().title(clue.title.clone().unwrap_or_else(|| "Clue".to_owned())));
    let hunt = Hunt::find_or_fail(clue.hunt_id).await?;
    let location = Location::find_or_fail(clue.location_id).await?;

    Ok(inertia::render("Admin/Clues/Show", props! { clue, hunt, location }))
}

pub async fn create(Query(filter): Query<ClueFilter>) -> laravel::Result<Page> {
    head::merge(Head::new().title("New Clue"));
    form(None, filter.hunt_id).await
}

pub async fn store(Valid(input): Valid<ClueForm>) -> laravel::Result<Redirect> {
    ensure_one_clue_per_location(&input, None).await?;

    let hints = Json(split_list(input.hints.as_deref()));
    let clue = create!(Clue { hints, ..input }).await?;
    inertia::flash("notice", "Clue was successfully created.")?;

    Ok(redirect!(show, &clue))
}

pub async fn edit(clue: Clue) -> laravel::Result<Page> {
    head::merge(Head::new().title("Edit Clue"));
    form(Some(clue), None).await
}

pub async fn update(mut clue: Clue, Valid(input): Valid<ClueForm>) -> laravel::Result<Redirect> {
    ensure_one_clue_per_location(&input, Some(clue.id)).await?;

    let hints = Json(split_list(input.hints.as_deref()));
    update!(clue { hints, ..input }).await?;
    inertia::flash("notice", "Clue was successfully updated.")?;

    Ok(redirect!(show, &clue))
}

pub async fn destroy(clue: Clue) -> laravel::Result<Redirect> {
    clue.delete().await?;
    inertia::flash("notice", "Clue was successfully deleted.")?;

    Ok(redirect!(index))
}

async fn form(clue: Option<Clue>, hunt_id: Option<i64>) -> laravel::Result<Page> {
    let hunts: Vec<Choice> = Hunt::query()
        .order_by(Hunt::name)
        .get()
        .await?
        .into_iter()
        .map(|hunt| Choice::new(hunt.id, hunt.name))
        .collect();
    let locations: Vec<Choice> = Location::query()
        .order_by(Location::name)
        .get()
        .await?
        .into_iter()
        .map(|location| Choice::new(location.id, location.name))
        .collect();

    Ok(inertia::render(
        "Admin/Clues/Form",
        props! { clue, hunt_id, hunts, locations, difficulties => difficulties() },
    ))
}

async fn ensure_one_clue_per_location(input: &ClueForm, except: Option<i64>) -> laravel::Result<()> {
    let mut query = Clue::query().filter(Clue::hunt_id.eq(input.hunt_id) & Clue::location_id.eq(input.location_id));
    if let Some(id) = except {
        query = query.filter(Clue::id.ne(id));
    }

    if query.exists().await? {
        invalid!(location_id => "This hunt already has a clue at this location.");
    }

    Ok(())
}
