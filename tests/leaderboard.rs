use app::models::{Adventure, AdventureStatus, Clue, Hunt, Team, User};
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
async fn the_leaderboard_is_public(app: Application) -> laravel::Result<()> {
    hunt_with_clues("Imperial Route", 1).await?;

    app.get("/leaderboard")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Leaderboard")
        .has_count("boards", 1)
        .equals("boards.0.name", "Imperial Route")
        .equals("boards.0.numeral", "I")
        .equals("boards.0.total", 0);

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
        .assert_inertia()
        .equals("boards.0.total", 2)
        .first("boards", |board| {
            board
                .scope("entries.0", |entry| {
                    entry
                        .equals("name", "Gemstones")
                        .equals("team", true)
                        .equals("member_count", 2)
                        .equals("solved", 3)
                        .equals("completed", true)
                        .equals("pct", 100)
                        .etc()
                })
                .scope("entries.1", |entry| {
                    entry.equals("name", "Linus").equals("solved", 2).etc()
                })
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn the_signed_in_player_is_pinned_when_off_the_page(app: Application) -> laravel::Result<()> {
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
        .assert_inertia()
        .equals("boards.0.pages", 2)
        .has_count("boards.0.entries", 5)
        .equals("boards.0.you.name", "Slowpoke")
        .equals("boards.0.you.rank", 6);

    app.get(format!("/leaderboard?page_{}=2", hunt.id))
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("boards.0.page", 2)
        .equals("boards.0.from", 6)
        .equals("boards.0.you", json!(null));

    Ok(())
}

#[laravel::test]
async fn abandoned_runs_and_unplayable_hunts_are_left_out(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues("Imperial Route", 1).await?;
    Hunt::factory().approved().create().name("Clueless").await?;
    let quitter = User::factory().create().await?;
    solved(&quitter, &hunt, &clues, AdventureStatus::Abandoned).await?;

    app.get("/leaderboard")
        .await
        .assert_inertia()
        .has_count("boards", 1)
        .equals("boards.0.total", 0);

    Ok(())
}

#[laravel::test]
async fn boards_refresh_on_their_own(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues("Imperial Route", 1).await?;
    let page = app.get("/leaderboard").await.assert_inertia();
    page.equals("boards.0.total", 0);

    let player = User::factory().create().await?;
    solved(&player, &hunt, &clues, AdventureStatus::Completed).await?;

    page.reload_only(&["boards"]).await.equals("boards.0.total", 1);

    Ok(())
}
