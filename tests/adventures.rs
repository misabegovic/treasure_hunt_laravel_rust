use app::models::{Adventure, AdventureStatus, Clue, Hunt, Location, User};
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
    let (hunt, _) = playable_hunt(1).await?;
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/hunts/{}/adventures", hunt.id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/adventures/{}", adventure.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/adventures/{}/check_location", adventure.id))
        .json(json!({ "latitude": 48.2, "longitude": 16.3 }))
        .await
        .assert_unauthorized();
    app.post(format!("/adventures/{}/claim_clue", adventure.id))
        .json(json!({ "claim_token": "x" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn players_start_an_adventure_on_the_first_clue(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (hunt, clues) = playable_hunt(2).await?;

    app.post(format!("/hunts/{}/adventures", hunt.id))
        .acting_as(&user)
        .await
        .assert_redirect()
        .assert_session_has("notice", "Adventure started! Good luck!");

    let adventure = user.adventures().first_or_fail().await?;
    assert_eq!(adventure.status, AdventureStatus::InProgress);
    assert_eq!(adventure.current_clue_id, Some(clues[0].id));

    Ok(())
}

#[laravel::test]
async fn starting_twice_resumes_the_active_adventure(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/hunts/{}/adventures", adventure.hunt_id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/adventures/{}", adventure.id))
        .assert_session_has("notice", "You already have an active adventure for this hunt!");

    assert_eq!(user.adventures().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_finished_hunt_can_be_played_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (mut adventure, _) = playing(&user, 1).await?;
    update!(adventure {
        status: AdventureStatus::Completed
    })
    .await?;

    app.post(format!("/hunts/{}/adventures", adventure.hunt_id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(user.adventures().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn hunts_without_clues_or_approval_cannot_be_started(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (empty, _) = playable_hunt(0).await?;
    let draft = Hunt::factory().create().await?;

    app.post(format!("/hunts/{}/adventures", empty.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/hunts/{}", empty.id))
        .assert_session_has("alert", "This hunt has no clues yet and cannot be started.");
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
        .assert_see("Mission · In progress")
        .assert_see("Clue 1 · Up next")
        .assert_see(clues[0].riddle.as_deref().unwrap())
        .assert_see("Check if I'm close")
        .assert_dont_see("Admin override");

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
    app.post(format!("{path}/check_location"))
        .acting_as(&intruder)
        .json(json!({ "latitude": 48.2, "longitude": 16.3 }))
        .await
        .assert_not_found();
    app.post(format!("{path}/claim_clue"))
        .acting_as(&intruder)
        .json(json!({ "claim_token": "x" }))
        .await
        .assert_not_found();
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Admin override");

    Ok(())
}

#[laravel::test]
async fn checking_and_claiming_a_location(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, clues) = playing(&user, 2).await?;
    let location = Location::find_or_fail(clues[0].location_id).await?;
    let path = format!("/adventures/{}", adventure.id);

    let response = app
        .post(format!("{path}/check_location"))
        .acting_as(&user)
        .json(json!({ "latitude": location.lat, "longitude": location.long, "accuracy": 10 }))
        .await;
    response
        .assert_ok()
        .assert_json(json!({ "can_claim": true, "temperature": { "level": "hot" } }))
        .assert_json_missing_path("distance");
    let token = response.json()["claim_token"].as_str().unwrap().to_owned();

    app.post(format!("{path}/claim_clue"))
        .acting_as(&user)
        .json(json!({ "claim_token": token }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "all_solved": false }));

    let adventure = adventure.fresh().await?.unwrap();
    assert_eq!(*adventure.solved_clue_ids, vec![clues[0].id]);

    Ok(())
}

#[laravel::test]
async fn far_away_checks_get_no_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/adventures/{}/check_location", adventure.id))
        .acting_as(&user)
        .json(json!({ "latitude": 40.0, "longitude": -74.0 }))
        .await
        .assert_ok()
        .assert_json(json!({ "can_claim": false, "claim_token": null, "temperature": { "level": "cold" } }));

    Ok(())
}

#[laravel::test]
async fn location_checks_report_problems(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (mut adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}/check_location", adventure.id);

    app.post(&path)
        .acting_as(&user)
        .json(json!({ "latitude": 48.2 }))
        .await
        .assert_bad_request()
        .assert_json(json!({ "error": "Latitude and longitude are required" }));
    app.post(&path)
        .acting_as(&user)
        .json(json!({ "latitude": 48.2, "longitude": 16.3, "accuracy": 500 }))
        .await
        .assert_forbidden();

    update!(adventure {
        current_clue_id: None::<i64>,
        last_check_at: None::<laravel::time::Timestamp>
    })
    .await?;
    app.post(&path)
        .acting_as(&user)
        .json(json!({ "latitude": 48.2, "longitude": 16.3 }))
        .await
        .assert_bad_request()
        .assert_json(json!({ "error": "No clue to solve" }));

    Ok(())
}

#[laravel::test]
async fn admins_get_debug_details(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (adventure, _) = playing(&admin, 1).await?;

    app.post(format!("/adventures/{}/check_location", adventure.id))
        .acting_as(&admin)
        .json(json!({ "latitude": 48.2, "longitude": 16.3, "accuracy": 12.5 }))
        .await
        .assert_ok()
        .assert_json_structure(json!([
            "distance",
            "unlock_radius",
            "user_location",
            "clue_location",
            "user_accuracy"
        ]));

    Ok(())
}

#[laravel::test]
async fn bad_claims_are_unauthorized(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;

    app.post(format!("/adventures/{}/claim_clue", adventure.id))
        .acting_as(&user)
        .json(json!({ "claim_token": "guess" }))
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": "Invalid claim token" }));

    Ok(())
}

#[laravel::test]
async fn only_admins_force_claims(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}/force_claim", adventure.id);

    app.post(&path)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": "Unauthorized. Admin access required." }));
    app.post(&path)
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "all_solved": true }));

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
    let path = format!("/adventures/{}/increment_hint_usage", adventure.id);

    app.post(&path)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "hints_used": 1 }))
        .assert_json_structure(json!(["hint", "revealed_hints", "next_hint_available_at"]));
    app.post(&path)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_too_many_requests()
        .assert_json(json!({ "error": "Please wait before revealing another hint" }))
        .assert_json_structure(json!([
            "cooldown_remaining",
            "cooldown_remaining_minutes",
            "next_hint_available_at"
        ]));

    Ok(())
}

#[laravel::test]
async fn players_abandon_in_progress_adventures_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (adventure, _) = playing(&user, 1).await?;
    let path = format!("/adventures/{}/abandon", adventure.id);

    app.delete(&path)
        .acting_as(&user)
        .await
        .assert_status(303)
        .assert_redirect_to(format!("/hunts/{}", adventure.hunt_id))
        .assert_session_has("notice", "Adventure abandoned.");

    let abandoned = adventure.fresh().await?.unwrap();
    assert_eq!(abandoned.status, AdventureStatus::Abandoned);
    assert_eq!(abandoned.current_clue_id, None);

    app.delete(&path)
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/adventures/{}", adventure.id))
        .assert_session_has("alert", "Only in-progress adventures can be abandoned.");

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
        .assert_ok()
        .assert_see("Route cleared")
        .assert_see("Behind the registration desk")
        .assert_see("RUBY-42")
        .assert_see(&user.email)
        .assert_dont_see("Check if I'm close");

    Ok(())
}

#[laravel::test]
async fn hints_are_safely_embedded_for_the_page_script(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().approved().create().await?;
    let clue = Clue::factory()
        .with_hints(&["It's '<b>bold</b>' & \"quoted\""])
        .create()
        .hunt(&hunt)
        .await?;
    let adventure = create!(Adventure {
        user: &user,
        hunt: &hunt,
        current_clue_id: clue.id
    })
    .await?;

    let response = app.get(format!("/adventures/{}", adventure.id)).acting_as(&user).await;
    response.assert_ok().assert_dont_see_html("<b>bold</b>");

    let html = response.text();
    let start = html.find("data-all-hints='").unwrap() + "data-all-hints='".len();
    let attribute = &html[start..start + html[start..].find('\'').unwrap()];
    let hints: Vec<String> = serde_json::from_str(&attribute.replace("&amp;", "&")).unwrap();
    assert_eq!(hints, ["It's '<b>bold</b>' & \"quoted\""]);

    Ok(())
}
