use app::models::{Clue, Hunt, Location, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_manifest_uses_the_conference_branding(app: Application) {
    app.get("/manifest.webmanifest")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/manifest+json")
        .assert_json(json!({ "name": "RubyConf Treasure Hunt", "start_url": "/", "display": "standalone", "theme_color": "#e30818" }));
}

#[laravel::test]
async fn pages_carry_the_branding_in_their_head(app: Application) {
    app.get("/")
        .await
        .assert_head()
        .title("RubyConf Austria 2026 — Treasure Hunt")
        .meta("theme-color", "#e30818");
}

fn app_for_another_event() -> Application {
    app::testing::configure()
        .with_envs([("CONFERENCE_SHORT_NAME", "Rust Hunt"), ("CONFERENCE_CITY", "Graz")])
        .create()
}

#[laravel::test(app = app_for_another_event)]
async fn rebranding_needs_only_environment_variables(app: Application) {
    app.get("/manifest.webmanifest")
        .await
        .assert_json(json!({ "name": "Rust Hunt" }));
    app.get("/").await.assert_inertia().equals("conference.city", "Graz");
}

#[laravel::test]
async fn offline_support_files_are_served(app: Application) {
    app.get("/service-worker.js")
        .await
        .assert_ok()
        .assert_see("OFFLINE_URL");
    app.get("/offline.html").await.assert_ok().assert_see("You're Offline");
}

#[laravel::test]
async fn missing_pages_render_the_error_page(app: Application) {
    app.get("/no-such-page")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn expired_forms_go_back_with_a_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/team")
        .acting_as(&user)
        .from("/team/create")
        .header("X-Inertia", "true")
        .header("origin", "https://evil.example")
        .header("sec-fetch-site", "cross-site")
        .form([("name", "Sneaky")])
        .await
        .assert_status(303)
        .assert_redirect_to("/team/create")
        .assert_session_has("status", "The page expired. Please try again.");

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

    Ok(())
}
