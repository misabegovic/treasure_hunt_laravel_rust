use app::models::{Clue, Hunt, Location, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_manifest_uses_the_conference_branding(app: Application) {
    app.get("/manifest")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/manifest+json")
        .assert_json(json!({
            "name": "RubyConf Treasure Hunt",
            "start_url": "/",
            "display": "standalone",
            "theme_color": "#e30818",
        }));
}

fn app_for_another_event() -> Application {
    app::testing::configure()
        .with_envs([("CONFERENCE_SHORT_NAME", "Rust Hunt"), ("CONFERENCE_CITY", "Graz")])
        .create()
}

#[laravel::test(app = app_for_another_event)]
async fn rebranding_needs_only_environment_variables(app: Application) {
    app.get("/manifest").await.assert_json(json!({ "name": "Rust Hunt" }));
    app.get("/")
        .await
        .assert_see("Hunt for treasure across")
        .assert_see("Graz");
}

#[laravel::test]
async fn offline_support_files_are_served(app: Application) {
    app.get("/service-worker.js")
        .await
        .assert_ok()
        .assert_see("OFFLINE_URL");
    app.get("/offline.html").await.assert_ok().assert_see("You're Offline");
    app.get("/").await.assert_see("serviceWorker.register");
}

#[laravel::test]
async fn missing_pages_get_the_branded_404(app: Application) {
    app.get("/no-such-page")
        .await
        .assert_not_found()
        .assert_see("Treasure Not Found")
        .assert_see("RubyConf Austria 2026");
}

#[laravel::test]
async fn expired_forms_get_the_branded_419(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/team")
        .acting_as(&user)
        .header("origin", "https://evil.example")
        .header("sec-fetch-site", "cross-site")
        .form([("name", "Sneaky")])
        .await
        .assert_status(419)
        .assert_see("Request Rejected");

    Ok(())
}

#[laravel::test]
async fn the_example_hunts_seed_idempotently(app: Application) -> laravel::Result<()> {
    app.seed(seeders::rubyconf_austria).await;
    seeders::rubyconf_austria().await?;

    assert_eq!(Hunt::query().count().await?, 2);
    assert_eq!(Location::query().count().await?, 34);
    assert_eq!(Clue::query().count().await?, 39);
    assert_eq!(Hunt::query().filter(Hunt::is_playable()).count().await?, 2);

    let hidden_city = Hunt::first_where(Hunt::name.eq("The Hidden City")).await?.unwrap();
    assert_eq!(hidden_city.treasure_access_code.as_deref(), Some("28736855"));
    let first_clue = Clue::find_or_fail(hidden_city.clue_ids().await?[0]).await?;
    assert_eq!(first_clue.title.as_deref(), Some("The Soldier's Palace"));
    assert_eq!(first_clue.hints.len(), 3);

    app.get("/leaderboard")
        .await
        .assert_see("The Hidden City")
        .assert_see("Vienna Reinvented");

    Ok(())
}
