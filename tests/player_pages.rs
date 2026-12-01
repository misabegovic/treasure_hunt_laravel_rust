use app::models::{Adventure, AdventureStatus, Clue, Hunt, Team, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_landing_page_lists_approved_hunts(app: Application) -> laravel::Result<()> {
    let approved = Hunt::factory().approved().create().name("Old Town Riddles").await?;
    create!(Clue::factory() { hunt: &approved }).await?;
    create!(Hunt::factory() { name: "Secret Draft" }).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("Hunt for treasure across")
        .assert_see("Old Town Riddles")
        .assert_see("1 clue")
        .assert_dont_see("Secret Draft");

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

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Greetings, Ada.")
        .assert_see("Currently exploring")
        .assert_see("50%")
        .assert_see(&format!("/adventures/{}", adventure.id))
        .assert_see("Awaiting")
        .assert_see("Join crew")
        .assert_see("Fellow explorers");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_hides_the_crew_link_for_team_members(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let team = create!(Team::factory() { name: "Gemstones" }).await?;
    team.members().attach(&user).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Gemstones")
        .assert_dont_see("Join crew");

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
        .assert_see("Mission brief")
        .assert_see("Walk the Ring.")
        .assert_see("Log in to begin");

    Ok(())
}

#[laravel::test]
async fn unavailable_hunts_redirect_home(app: Application) -> laravel::Result<()> {
    let draft = Hunt::factory().create().await?;

    app.get(format!("/hunts/{}", draft.id))
        .await
        .assert_redirect_to("/")
        .assert_session_has("alert", "Hunt not found or not available.");
    app.get("/hunts/999999").await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_hunt_brief_offers_to_start_or_resume(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().create().await?;
    let clue = create!(Clue::factory() { hunt: &hunt }).await?;
    let path = format!("/hunts/{}", hunt.id);

    app.get(&path).acting_as(&user).await.assert_see("Start adventure");

    create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: clue.id
    })
    .await?;
    app.get(&path).acting_as(&user).await.assert_see("Resume mission");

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
        .assert_see("Past attempts · 6")
        .assert_see("1–5 of 6")
        .assert_see("Next →");
    app.get(format!("/hunts/{}?past_page=2", hunt.id))
        .acting_as(&user)
        .await
        .assert_see("6–6 of 6")
        .assert_see("← Prev");

    Ok(())
}
