use app::models::{Clue, Hunt, Location};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn stats_are_public_json(app: Application) -> laravel::Result<()> {
    let hunt = Hunt::factory().approved().create().await?;
    create!(Clue::factory() { hunt: &hunt }).await?;
    create!(Clue::factory() { hunt: &hunt }).await?;
    create!(Clue::factory() { hunt: Hunt::factory() }).await?;
    create!(Location::factory() { city: "Graz", country: "Austria" }).await?;

    app.get("/api/stats")
        .await
        .assert_ok()
        .assert_json(json!({ "hunts": 1, "clues": 2, "locations": 4, "cities": 2, "countries": 1 }))
        .assert_json_structure(json!(["generated_at"]));

    Ok(())
}

#[laravel::test]
async fn stats_are_cached_for_five_minutes(app: Application) -> laravel::Result<()> {
    app.get("/api/stats").await.assert_json(json!({ "hunts": 0 }));

    Hunt::factory().approved().create().await?;
    app.get("/api/stats").await.assert_json(json!({ "hunts": 0 }));

    app.travel(6.minutes());
    app.get("/api/stats").await.assert_json(json!({ "hunts": 1 }));

    Ok(())
}
