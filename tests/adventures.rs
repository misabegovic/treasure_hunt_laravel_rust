use app::events::{AdventureProgressed, LeaderboardChanged, TeamChanged};
use app::models::{Adventure, AdventureStatus, Clue, Hunt, Location, Team, User};
use laravel::broadcast;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn playable_hunt(clues: usize) -> laravel::Result<(Hunt, Vec<Clue>)> {
    let hunt = Hunt::factory().approved().create().await?;
    let mut created = Vec::new();
    for _ in 0..clues {
        let location = create!(Location::factory() { unlock_radius: 50 }).await?;
        created.push(create!(Clue::factory() { hunt: &hunt, location: &location }).await?);
    }

    Ok((hunt, created))
}

async fn playing(user: &User, clues: usize) -> laravel::Result<(Adventure, Vec<Clue>)> {
    let (hunt, clues) = playable_hunt(clues).await?;
    let adventure = create!(Adventure {
        user,
        hunt: &hunt,
        current_clue_id: clues[0].id
    })
    .await?;

    Ok((adventure, clues))
}

#[laravel::test]
async fn guests_must_log_in_to_play(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/hunts/{}/adventures", adventure.hunt_id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/adventures/{}", adventure.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/adventures/{}/location-checks", adventure.id))
        .form([("latitude", "48.2"), ("longitude", "16.3")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn players_start_an_adventure_on_the_first_clue(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let (hunt, clues) = playable_hunt(2).await?;

    app.post(format!("/hunts/{}/adventures", hunt.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let adventure = user.adventures().first_or_fail().await?;
    assert_eq!(adventure.status, AdventureStatus::InProgress);
    assert_eq!(adventure.current_clue_id, Some(clues[0].id));
    broadcasts.assert_broadcasted::<LeaderboardChanged>();

    Ok(())
}

#[laravel::test]
async fn starting_twice_resumes_the_active_adventure(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/hunts/{}/adventures", adventure.hunt_id))
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Adventures/Show")
        .flash("notice", "You already have an active adventure for this hunt!");

    assert_eq!(user.adventures().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn hunts_without_clues_or_approval_cannot_be_started(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (empty, _) = playable_hunt(0).await?;
    let draft = Hunt::factory().create().await?;

    app.post(format!("/hunts/{}/adventures", empty.id))
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("alert", "This hunt has no clues yet and cannot be started.");
    app.post(format!("/hunts/{}/adventures", draft.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(user.adventures().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn players_see_their_current_clue(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, clues) = playing(&user, 2).await?;

    app.get(format!("/adventures/{}", adventure.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Adventures/Show")
        .equals("play.status", "in_progress")
        .equals("play.clue.number", 1)
        .equals("play.clue.prompt", clues[0].riddle.clone().unwrap())
        .equals("play.progress.total", 2)
        .equals("play.treasure", json!(null))
        .equals("can.play", true)
        .equals("can.force_claim", false);

    Ok(())
}

#[laravel::test]
async fn other_players_adventures_are_hidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (adventure, _) = playing(&owner, 1).await?;
    let path = format!("/adventures/{}", adventure.id);

    app.get(&path).acting_as(&intruder).await.assert_not_found();
    app.post(format!("{path}/location-checks"))
        .acting_as(&intruder)
        .form([("latitude", "48.2"), ("longitude", "16.3")])
        .await
        .assert_not_found();
    app.post(format!("{path}/claims"))
        .acting_as(&intruder)
        .form([("claim_token", "x")])
        .await
        .assert_not_found();
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can.force_claim", true);

    Ok(())
}

#[laravel::test]
async fn checking_and_claiming_a_location(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let (adventure, clues) = playing(&user, 2).await?;
    let location = Location::find_or_fail(clues[0].location_id).await?;
    let path = format!("/adventures/{}", adventure.id);
    let (lat, long) = (location.lat.to_string(), location.long.to_string());

    let page = app
        .post(format!("{path}/location-checks"))
        .acting_as(&user)
        .from(&path)
        .form([
            ("latitude", lat.as_str()),
            ("longitude", long.as_str()),
            ("accuracy", "10"),
        ])
        .follow_redirects()
        .await
        .assert_inertia();
    page.flash("check.can_claim", true)
        .flash("check.temperature.level", "hot")
        .missing_flash("check.debug");

    let token = adventure.fresh().await?.unwrap().current_clue_claim_token.unwrap();
    app.post(format!("{path}/claims"))
        .acting_as(&user)
        .from(&path)
        .form([("claim_token", token.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("notice", "Clue claimed!")
        .equals("play.progress.solved", 1)
        .equals("play.clue.number", 2);

    assert_eq!(*adventure.fresh().await?.unwrap().solved_clue_ids, vec![clues[0].id]);
    broadcasts.assert_broadcasted_where::<LeaderboardChanged>(|event| event.channels == ["leaderboard"]);

    Ok(())
}

#[laravel::test]
async fn far_away_checks_get_no_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}", adventure.id);

    app.post(format!("{path}/location-checks"))
        .acting_as(&user)
        .from(&path)
        .form([("latitude", "40.0"), ("longitude", "-74.0")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("check.can_claim", false)
        .flash("check.claim_token", json!(null))
        .flash("check.temperature.level", "cold");

    Ok(())
}

#[laravel::test]
async fn location_checks_report_problems_as_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (mut adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}", adventure.id);
    let checks = format!("{path}/location-checks");

    app.post(&checks)
        .acting_as(&user)
        .from(&path)
        .form([("latitude", "48.2")])
        .await
        .assert_invalid(&["longitude"]);
    app.post(&checks)
        .acting_as(&user)
        .from(&path)
        .form([("latitude", "48.2"), ("longitude", "16.3"), ("accuracy", "500")])
        .await
        .assert_invalid_messages(&[("location", "GPS signal too weak (±500m)")]);

    update!(adventure {
        current_clue_id: None::<i64>,
        last_check_at: None::<laravel::time::Timestamp>
    })
    .await?;
    app.post(&checks)
        .acting_as(&user)
        .from(&path)
        .form([("latitude", "48.2"), ("longitude", "16.3")])
        .await
        .assert_invalid_messages(&[("location", "No clue to solve")]);

    Ok(())
}

#[laravel::test]
async fn admins_get_debug_details(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (adventure, _) = playing(&admin, 1).await?;
    let path = format!("/adventures/{}", adventure.id);

    app.post(format!("{path}/location-checks"))
        .acting_as(&admin)
        .from(&path)
        .form([("latitude", "48.2"), ("longitude", "16.3"), ("accuracy", "12.5")])
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("check.debug.distance")
        .flash("check.debug.accuracy", 12.5);

    Ok(())
}

#[laravel::test]
async fn bad_claims_are_validation_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}", adventure.id);

    app.post(format!("{path}/claims"))
        .acting_as(&user)
        .from(&path)
        .form([("claim_token", "guess")])
        .await
        .assert_invalid_messages(&[("claim_token", "Invalid claim token")]);

    Ok(())
}

#[laravel::test]
async fn only_admins_force_claims(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}", adventure.id);

    app.post(format!("{path}/forced-claims"))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post(format!("{path}/forced-claims"))
        .acting_as(&admin)
        .from(&path)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("notice", "Route cleared!");

    assert_eq!(adventure.fresh().await?.unwrap().status, AdventureStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn claims_move_teammates_on_live(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let admin = User::factory().admin().create().await?;
    let player = User::factory().create().await?;
    let teammate = User::factory().create().await?;
    let team = Team::factory().create().await?;
    team.members().attach([&player, &teammate]).await?;
    let (adventure, clues) = playing(&player, 2).await?;
    let teammate_adventure = create!(Adventure {
        user: &teammate,
        hunt_id: adventure.hunt_id,
        current_clue_id: clues[0].id
    })
    .await?;

    app.post(format!("/adventures/{}/forced-claims", adventure.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let channel = format!("private-adventures.{}", teammate_adventure.id);
    broadcasts.assert_broadcasted_where::<AdventureProgressed>(|event| event.channels == [channel.as_str()]);
    let team_channel = format!("private-teams.{}", team.id);
    broadcasts.assert_broadcasted_where::<TeamChanged>(|event| event.channels == [team_channel.as_str()]);
    assert_eq!(
        *teammate_adventure.fresh().await?.unwrap().solved_clue_ids,
        vec![clues[0].id]
    );

    Ok(())
}

#[laravel::test]
async fn the_play_prop_goes_live_on_the_adventures_channel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    let page = app
        .get(format!("/adventures/{}", adventure.id))
        .acting_as(&user)
        .await
        .assert_inertia();
    page.reload_only(&["play"]).await.has("play.progress").missing("hunt");

    Ok(())
}

#[laravel::test]
async fn hints_are_revealed_then_cool_down(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().create().await?;
    let clue = Clue::factory()
        .with_hints(&["North", "Red door"])
        .create()
        .hunt(&hunt)
        .await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: clue.id
    })
    .await?;
    let path = format!("/adventures/{}", adventure.id);

    app.post(format!("{path}/hints"))
        .acting_as(&user)
        .from(&path)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("notice", "Hint revealed.")
        .equals("play.hints_used", 1)
        .has_count("play.hints.revealed", 1)
        .has("play.hints.next_available_at");
    app.post(format!("{path}/hints"))
        .acting_as(&user)
        .from(&path)
        .await
        .assert_invalid_messages(&[("hint", "Please wait before revealing another hint")]);

    Ok(())
}

#[laravel::test]
async fn players_abandon_in_progress_adventures_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}/abandonments", adventure.id);

    app.post(&path)
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/hunts/{}", adventure.hunt_id));

    let abandoned = adventure.fresh().await?.unwrap();
    assert_eq!(abandoned.status, AdventureStatus::Abandoned);
    assert_eq!(abandoned.current_clue_id, None);

    app.post(&path)
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("alert", "Only in-progress adventures can be abandoned.");

    Ok(())
}

#[laravel::test]
async fn finishing_reveals_the_treasure(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().with_treasure().create().await?;
    let clue = create!(Clue::factory() { hunt: &hunt }).await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        status: AdventureStatus::Completed,
        solved_clue_ids: Json(vec![clue.id]),
    })
    .await?;

    app.get(format!("/adventures/{}", adventure.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("play.all_solved", true)
        .equals("play.clue", json!(null))
        .equals("play.treasure.location", "Behind the registration desk")
        .equals("play.treasure.access_code", "RUBY-42")
        .equals("play.treasure.image_url", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_treasure_stays_hidden_until_the_end(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().with_treasure().create().await?;
    let clue = create!(Clue::factory() { hunt: &hunt }).await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: clue.id
    })
    .await?;

    app.get(format!("/adventures/{}", adventure.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("play.treasure", json!(null))
        .equals("hunt.completion_message", json!(null));

    Ok(())
}
