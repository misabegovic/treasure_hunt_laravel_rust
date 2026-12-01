use app::models::{Adventure, AdventureStatus, Clue, Hunt, Location, Team, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn hunt_with_clues(name: &str, count: usize) -> laravel::Result<(Hunt, Vec<i64>)> {
    let hunt = Hunt::factory().approved().create().name(name).await?;
    let mut ids = Vec::new();
    for _ in 0..count {
        ids.push(create!(Clue::factory() { hunt: &hunt }).await?.id);
    }
    Ok((hunt, ids))
}

async fn solved(user: &User, hunt: &Hunt, clue_ids: &[i64], status: AdventureStatus) -> laravel::Result<()> {
    create!(Adventure {
        user,
        hunt,
        status,
        solved_clue_ids: Json(clue_ids.to_vec())
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn the_leaderboard_is_public_and_lists_hunts(app: Application) -> laravel::Result<()> {
    hunt_with_clues("Imperial Route", 1).await?;

    app.get("/leaderboard")
        .await
        .assert_ok()
        .assert_see("Leaderboard")
        .assert_see("Imperial Route")
        .assert_see("No one has started this route yet.");

    Ok(())
}

#[laravel::test]
async fn teams_rank_by_their_best_adventure_and_solo_players_by_their_own(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues("Imperial Route", 3).await?;
    let ada = create!(User::factory() { first_name: "Ada", last_name: "Lovelace" }).await?;
    let grace = create!(User::factory() { first_name: "Grace", last_name: "Hopper" }).await?;
    let solo = create!(User::factory() { first_name: "Linus", last_name: None::<String> }).await?;
    let team = create!(Team::factory() { name: "Gemstones" }).await?;
    team.members().attach([&ada, &grace]).await?;

    solved(&ada, &hunt, &clues[..1], AdventureStatus::InProgress).await?;
    solved(&grace, &hunt, &clues, AdventureStatus::Completed).await?;
    solved(&solo, &hunt, &clues[..2], AdventureStatus::InProgress).await?;

    app.get("/leaderboard")
        .await
        .assert_ok()
        .assert_see_in_order(&["Gemstones", "2 crew", "Finished", "3/3", "Linus", "2/3"])
        .assert_see("2 explorers");

    Ok(())
}

#[laravel::test]
async fn the_signed_in_player_is_highlighted_even_off_the_page(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues("Imperial Route", 2).await?;
    for _ in 0..6 {
        let user = User::factory().create().await?;
        solved(&user, &hunt, &clues, AdventureStatus::Completed).await?;
    }
    let me = create!(User::factory() { first_name: "Slowpoke", last_name: None::<String> }).await?;
    solved(&me, &hunt, &[], AdventureStatus::InProgress).await?;

    app.get("/leaderboard")
        .acting_as(&me)
        .await
        .assert_see("1–5 of 7")
        .assert_see("Slowpoke")
        .assert_see(">07<")
        .assert_see(&format!("page_{}=2", hunt.id));

    app.get(format!("/leaderboard?page_{}=2", hunt.id))
        .acting_as(&me)
        .await
        .assert_see("6–7 of 7");

    Ok(())
}

#[laravel::test]
async fn abandoned_runs_and_unplayable_hunts_are_left_out(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues("Imperial Route", 1).await?;
    Hunt::factory().approved().create().name("Clueless").await?;
    let quitter = create!(User::factory() { first_name: "Quitter", last_name: None::<String> }).await?;
    solved(&quitter, &hunt, &clues, AdventureStatus::Abandoned).await?;

    app.get("/leaderboard")
        .await
        .assert_dont_see("Quitter")
        .assert_dont_see("Clueless");

    Ok(())
}

#[laravel::test]
async fn stats_are_public_json(app: Application) -> laravel::Result<()> {
    let (hunt, _) = hunt_with_clues("Imperial Route", 2).await?;
    create!(Clue::factory() { hunt: Hunt::factory() }).await?;
    create!(Location::factory() { city: "Graz", country: "Austria" }).await?;
    let _ = hunt;

    app.get("/stats")
        .await
        .assert_ok()
        .assert_json(json!({ "hunts": 1, "clues": 2, "locations": 4, "cities": 2, "countries": 1 }))
        .assert_json_structure(json!(["generated_at"]));
    app.get("/stats.json").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn stats_are_cached_for_five_minutes(app: Application) -> laravel::Result<()> {
    app.get("/stats").await.assert_json(json!({ "hunts": 0 }));

    Hunt::factory().approved().create().await?;
    app.get("/stats").await.assert_json(json!({ "hunts": 0 }));

    app.travel(6.minutes());
    app.get("/stats").await.assert_json(json!({ "hunts": 1 }));

    Ok(())
}
