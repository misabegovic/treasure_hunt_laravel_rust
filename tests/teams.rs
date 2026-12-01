use app::events::TeamChanged;
use app::models::{Adventure, AdventureStatus, Clue, Hunt, Team, User};
use laravel::broadcast;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn team_with(members: &[&User]) -> laravel::Result<Team> {
    let team = create!(Team::factory() { name: "Gemstones", invite_code: "GEM123" }).await?;
    team.members().attach(members.to_vec()).await?;
    Ok(team)
}

#[laravel::test]
async fn teams_require_login(app: Application) {
    app.get("/team").await.assert_redirect_to("/login");
    app.get("/team/create").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn players_without_a_team_are_offered_to_create_or_join(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/team/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Team/Create");
    app.get("/team")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Team/Create")
        .flash("alert", "You are not in a team.");

    Ok(())
}

#[laravel::test]
async fn team_members_skip_the_new_team_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    team_with(&[&user]).await?;

    app.get("/team/create")
        .acting_as(&user)
        .await
        .assert_redirect_to("/team");

    Ok(())
}

#[laravel::test]
async fn creating_a_team_makes_you_its_first_member(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/team")
        .acting_as(&user)
        .form([("name", "Ruby Hunters")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Team/Show")
        .flash("notice", "Team created!");

    let team = user.team().await?.unwrap();
    assert_eq!(team.name, "Ruby Hunters");
    assert_eq!(team.invite_code.len(), 6);
    assert_eq!(team.invite_code, team.invite_code.to_uppercase());

    Ok(())
}

#[laravel::test]
async fn team_names_must_be_present_short_and_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Team::factory() { name: "Gemstones" }).await?;

    app.post("/team")
        .acting_as(&user)
        .from("/team/create")
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);
    app.post("/team")
        .acting_as(&user)
        .from("/team/create")
        .form([("name", "x".repeat(51).as_str())])
        .await
        .assert_invalid(&["name"]);
    app.post("/team")
        .acting_as(&user)
        .from("/team/create")
        .form([("name", "GEMSTONES")])
        .await
        .assert_invalid_messages(&[("name", "already been taken")]);

    assert!(user.team().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn players_join_by_invite_code_in_any_case(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let captain = User::factory().create().await?;
    let user = User::factory().create().await?;
    let team = team_with(&[&captain]).await?;

    app.post("/team/membership")
        .acting_as(&user)
        .form([("invite_code", " gem123 ")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("notice", "Joined Gemstones!");

    assert_eq!(user.team().await?.map(|t| t.id), Some(team.id));
    broadcasts.assert_broadcasted::<TeamChanged>();

    Ok(())
}

#[laravel::test]
async fn invalid_codes_and_second_teams_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/team/membership")
        .acting_as(&user)
        .from("/team/create")
        .form([("invite_code", "NOPE00")])
        .await
        .assert_invalid_messages(&[("invite_code", "Invalid invite code.")]);

    let other = User::factory().create().await?;
    team_with(&[&other]).await?;
    create!(Team::factory() { invite_code: "OTHER1" })
        .await?
        .members()
        .attach(&user)
        .await?;

    app.post("/team/membership")
        .acting_as(&user)
        .form([("invite_code", "GEM123")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("alert", "You must leave your current team first.");

    Ok(())
}

#[laravel::test]
async fn joining_merges_progress_with_the_crew(app: Application) -> laravel::Result<()> {
    let captain = User::factory().create().await?;
    let user = User::factory().create().await?;
    team_with(&[&captain]).await?;
    let hunt = Hunt::factory().approved().create().await?;
    let first = create!(Clue::factory() { hunt: &hunt }).await?;
    let second = create!(Clue::factory() { hunt: &hunt }).await?;
    create!(Adventure {
        user: &captain,
        hunt: &hunt,
        current_clue_id: second.id,
        solved_clue_ids: Json(vec![first.id]),
    })
    .await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: first.id
    })
    .await?;

    app.post("/team/membership")
        .acting_as(&user)
        .form([("invite_code", "GEM123")])
        .await
        .assert_redirect();

    let adventure = adventure.fresh().await?.unwrap();
    assert_eq!(*adventure.solved_clue_ids, vec![first.id]);
    assert_eq!(adventure.current_clue_id, Some(second.id));

    Ok(())
}

#[laravel::test]
async fn the_team_page_shows_the_crew(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { first_name: "Ada", last_name: "Lovelace" }).await?;
    let mate = create!(User::factory() { first_name: "Grace", last_name: "Hopper" }).await?;
    team_with(&[&user, &mate]).await?;
    let hunt = Hunt::factory().create().name("Old Town").await?;
    create!(Clue::factory() { hunt: &hunt }).await?;
    create!(Adventure {
        user: &mate,
        hunt: &hunt
    })
    .await?;

    let page = app.get("/team").acting_as(&user).await.assert_inertia();
    page.component("Team/Show")
        .equals("team.name", "Gemstones")
        .equals("team.invite_code", "GEM123")
        .equals("has_completed", false)
        .has_count("members", 2)
        .equals("members.0.name", "Ada Lovelace")
        .equals("progress.0.name", "Old Town")
        .equals("progress.0.progress.total", 1);
    page.reload_only(&["members", "progress"])
        .await
        .has_count("members", 2)
        .missing("team");

    Ok(())
}

#[laravel::test]
async fn leaving_removes_you_and_deletes_an_empty_team(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mate = User::factory().create().await?;
    let team = team_with(&[&user, &mate]).await?;

    app.delete("/team/membership")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    assert!(user.team().await?.is_none());
    app.assert_model_exists(&team).await;

    app.delete("/team/membership")
        .acting_as(&mate)
        .await
        .assert_redirect_to("/dashboard");
    app.assert_model_missing(&team).await;

    Ok(())
}

#[laravel::test]
async fn teams_that_finished_a_hunt_are_locked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mate = User::factory().create().await?;
    team_with(&[&user, &mate]).await?;
    create!(Adventure::factory() { user: &mate, status: AdventureStatus::Completed }).await?;

    app.get("/team")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("has_completed", true);
    app.delete("/team/membership")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("alert", "You cannot leave a team that has claimed treasure.");

    assert!(user.team().await?.is_some());

    Ok(())
}

#[laravel::test]
async fn invite_codes_can_be_regenerated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let team = team_with(&[&user]).await?;

    app.put("/team/invite-code")
        .acting_as(&user)
        .await
        .assert_redirect_to("/team");

    assert_ne!(team.fresh().await?.unwrap().invite_code, "GEM123");

    Ok(())
}

fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "test"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn only_members_may_listen_to_a_team(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let team = team_with(&[&member]).await?;
    let channel = format!("private-teams.{}", team.id);

    app.post("/broadcasting/auth")
        .acting_as(&member)
        .form([("socket_id", "1.1"), ("channel_name", channel.as_str())])
        .await
        .assert_ok();
    app.post("/broadcasting/auth")
        .acting_as(&stranger)
        .form([("socket_id", "1.1"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    Ok(())
}
