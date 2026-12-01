use app::models::{Adventure, AdventureStatus, Clue, Hunt, Team, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_landing_page_lists_approved_hunts(app: Application) -> laravel::Result<()> {
    let approved = Hunt::factory().approved().create().name("Old Town Riddles").await?;
    create!(Clue::factory() { hunt: &approved }).await?;
    Hunt::factory().create().name("Secret Draft").await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .has_count("hunts", 1)
        .equals("hunts.0.name", "Old Town Riddles")
        .equals("hunts.0.clues", 1);

    Ok(())
}

#[laravel::test]
async fn pages_render_their_title_on_the_server(app: Application) -> laravel::Result<()> {
    let hunt = Hunt::factory().approved().create().name("Old Town").await?;

    app.get(format!("/hunts/{}", hunt.id))
        .await
        .assert_head()
        .title("Old Town · RubyConf Austria 2026");
    app.get("/leaderboard")
        .await
        .assert_head()
        .title("Leaderboard · RubyConf Austria 2026");

    Ok(())
}

#[laravel::test]
async fn signed_in_players_land_on_their_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_each_route_and_its_state(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { first_name: "ada.lovelace", last_name: None::<String> }).await?;
    let active = Hunt::factory().approved().create().name("Active Route").await?;
    let idle = Hunt::factory().approved().create().name("Idle Route").await?;
    let clue = create!(Clue::factory() { hunt: &active }).await?;
    create!(Clue::factory() { hunt: &active }).await?;
    create!(Clue::factory() { hunt: &idle }).await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &active,
        current_clue_id: clue.id,
        solved_clue_ids: Json(vec![clue.id]),
    })
    .await?;

    let page = app.get("/dashboard").acting_as(&user).await.assert_inertia();
    page.component("Dashboard")
        .equals("greeting", "Ada")
        .has_count("routes", 2)
        .equals("routes.0.name", "Active Route")
        .equals("routes.0.state", "active")
        .equals("routes.0.adventure_id", adventure.id)
        .equals("routes.0.progress.pct", 50)
        .equals("routes.1.state", "idle")
        .missing("explorers")
        .deferred("default", &["explorers"]);

    page.load_deferred_props()
        .await
        .has_count("explorers", 1)
        .equals("explorers.0.name", "ada.lovelace")
        .equals("explorers.0.is_current", true);

    Ok(())
}

#[laravel::test]
async fn team_members_see_their_crew_in_the_shared_props(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let team = create!(Team::factory() { name: "Gemstones" }).await?;
    team.members().attach(&user).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.team.name", "Gemstones");

    Ok(())
}

#[laravel::test]
async fn approved_hunts_are_public(app: Application) -> laravel::Result<()> {
    let hunt = Hunt::factory()
        .approved()
        .create()
        .name("Old Town")
        .description("Walk the Ring.")
        .await?;
    create!(Clue::factory() { hunt: &hunt }).await?;

    app.get(format!("/hunts/{}", hunt.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Hunts/Show")
        .equals("hunt.description", "Walk the Ring.")
        .equals("progress.total", 1)
        .equals("adventure_id", json!(null))
        .missing("past");

    Ok(())
}

#[laravel::test]
async fn unavailable_hunts_are_not_found(app: Application) -> laravel::Result<()> {
    let draft = Hunt::factory().create().await?;

    app.get(format!("/hunts/{}", draft.id)).await.assert_not_found();
    app.get("/hunts/999999").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_hunt_brief_offers_to_resume(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().create().await?;
    let clue = create!(Clue::factory() { hunt: &hunt }).await?;
    let path = format!("/hunts/{}", hunt.id);

    app.get(&path)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("adventure_id", json!(null));

    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: clue.id
    })
    .await?;
    app.get(&path)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("adventure_id", adventure.id);

    Ok(())
}

#[laravel::test]
async fn past_attempts_are_paginated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().create().await?;
    create!(Clue::factory() { hunt: &hunt }).await?;
    for _ in 0..6 {
        create!(Adventure {
            user: &user,
            hunt: &hunt,
            status: AdventureStatus::Completed
        })
        .await?;
    }

    app.get(format!("/hunts/{}", hunt.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("past.count", 6)
        .equals("past.pages", 2)
        .has_count("past.data", 5);
    app.get(format!("/hunts/{}?past_page=2", hunt.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("past.page", 2)
        .equals("past.from", 6)
        .has_count("past.data", 1);

    Ok(())
}
