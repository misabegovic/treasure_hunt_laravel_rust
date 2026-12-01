use app::actions::{anti_cheat, claims, hints, location_check};
use app::models::{Adventure, AdventureStatus, Clue, Hunt, Location, Team, User};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const SPOT: (f64, f64) = (48.2082, 16.3738);

/// An approved hunt with `count` clues at the same spot, and an adventure on the first clue.
async fn adventure_on_hunt(count: usize) -> laravel::Result<(Adventure, Vec<Clue>)> {
    let hunt = Hunt::factory().approved().create().await?;
    let mut clues = Vec::new();
    for _ in 0..count {
        let location = Location::factory().at(SPOT.0, SPOT.1).create().await?;
        clues.push(create!(Clue::factory() { hunt: &hunt, location: &location }).await?);
    }
    let adventure = create!(Adventure::factory() { hunt: &hunt, current_clue_id: clues[0].id }).await?;

    Ok((adventure, clues))
}

async fn with_token(adventure: &mut Adventure, token: &str) -> laravel::Result<()> {
    let expires_at: laravel::time::Timestamp = (laravel::now() + 2.minutes()).into();
    update!(adventure {
        current_clue_claim_token: token,
        current_clue_claim_token_expires_at: expires_at,
    })
    .await?;
    Ok(())
}

// --- Anti-cheat ---

#[laravel::test]
async fn a_first_check_is_allowed_and_recorded(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;

    assert!(anti_cheat::check(&mut adventure, 48.1, 16.1, Some(20.0)).await?.is_ok());

    let adventure = adventure.fresh().await?.unwrap();
    assert_eq!(adventure.last_check_lat, Some(48.1));
    assert_eq!(adventure.last_check_long, Some(16.1));
    assert!(adventure.last_check_at.is_some());

    Ok(())
}

#[laravel::test]
async fn weak_gps_fixes_are_rejected(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;

    let error = anti_cheat::check(&mut adventure, 48.1, 16.1, Some(151.0))
        .await?
        .unwrap_err();
    assert_eq!(error, "GPS signal too weak (±151m). Move outdoors for better accuracy.");

    assert!(
        anti_cheat::check(&mut adventure, 48.1, 16.1, Some(150.0))
            .await?
            .is_ok()
    );

    Ok(())
}

#[laravel::test]
async fn checks_without_accuracy_are_allowed(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;

    assert!(anti_cheat::check(&mut adventure, 48.1, 16.1, None).await?.is_ok());

    Ok(())
}

#[laravel::test]
async fn rapid_checks_are_rate_limited_without_recording(app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    app.freeze_second();

    anti_cheat::check(&mut adventure, 48.1, 16.1, None).await?.unwrap();
    app.travel(2.seconds());

    let error = anti_cheat::check(&mut adventure, 49.0, 17.0, None).await?.unwrap_err();
    assert_eq!(error, "Too many location checks. Wait a few seconds and try again.");
    assert_eq!(adventure.fresh().await?.unwrap().last_check_lat, Some(48.1));

    app.travel(1.seconds());
    assert!(anti_cheat::check(&mut adventure, 49.0, 17.0, None).await?.is_ok());

    Ok(())
}

#[laravel::test]
async fn fast_travel_across_the_city_is_allowed(app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;

    anti_cheat::check(&mut adventure, 48.2082, 16.3738, None)
        .await?
        .unwrap();
    app.travel(10.seconds());

    // Several kilometres in seconds, as on the U-Bahn...
    assert!(anti_cheat::check(&mut adventure, 48.1850, 16.3122, None).await?.is_ok());

    Ok(())
}

// --- Location checks ---

#[laravel::test]
async fn players_within_the_radius_get_a_claim_token(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    let location = create!(Location::factory() { unlock_radius: 100 }).await?;

    let check = location_check::check(&mut adventure, &location, location.lat, location.long).await?;

    assert!(check.can_claim);
    assert_eq!(check.distance, 0.0);
    assert_eq!(check.temperature.level, "hot");
    let token = check.claim_token.unwrap();
    assert_eq!(token.len(), 64);
    assert_eq!(adventure.fresh().await?.unwrap().current_clue_claim_token, Some(token));

    Ok(())
}

#[laravel::test]
async fn players_outside_the_radius_get_no_token(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    let location = create!(Location::factory() { unlock_radius: 50 }).await?;

    // About 111 m north...
    let check = location_check::check(&mut adventure, &location, location.lat + 0.001, location.long).await?;

    assert!(!check.can_claim);
    assert!(check.claim_token.is_none());
    assert_eq!(check.temperature.level, "closer");
    assert_eq!(check.distance, (check.distance * 100.0).round() / 100.0);

    Ok(())
}

#[laravel::test]
async fn checks_default_to_a_50_meter_radius(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    let location = create!(Location::factory() { unlock_radius: None::<i32> }).await?;

    let check = location_check::check(&mut adventure, &location, location.lat + 0.0006, location.long).await?;

    assert_eq!(check.unlock_radius, 50);
    assert!(!check.can_claim);

    Ok(())
}

#[laravel::test]
fn temperature_reflects_the_distance() {
    assert_eq!(location_check::temperature(10.0).level, "hot");
    assert_eq!(location_check::temperature(50.0).level, "hot");
    assert_eq!(location_check::temperature(75.0).level, "warm");
    assert_eq!(location_check::temperature(150.0).level, "closer");
    assert_eq!(location_check::temperature(5_000.0).level, "cold");
    assert_eq!(
        location_check::temperature(10.0).message,
        "🔥 You're very close! Time to claim!"
    );
}

// --- Claims ---

#[laravel::test]
async fn a_valid_token_claims_the_clue(_app: Application) -> laravel::Result<()> {
    let (mut adventure, clues) = adventure_on_hunt(2).await?;
    with_token(&mut adventure, "secret").await?;

    assert_eq!(claims::claim(adventure.id, Some("secret"), false).await?, Ok(()));

    let adventure = adventure.fresh().await?.unwrap();
    assert_eq!(*adventure.solved_clue_ids, vec![clues[0].id]);
    assert_eq!(adventure.current_clue_id, Some(clues[1].id));
    assert_eq!(adventure.current_clue_claim_token, None);
    assert_eq!(adventure.current_clue_claim_token_expires_at, None);

    Ok(())
}

#[laravel::test]
async fn claims_need_a_matching_unexpired_token(app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    with_token(&mut adventure, "secret").await?;

    assert_eq!(
        claims::claim(adventure.id, None, false).await?,
        Err("Claim token is required")
    );
    assert_eq!(
        claims::claim(adventure.id, Some(""), false).await?,
        Err("Claim token is required")
    );
    assert_eq!(
        claims::claim(adventure.id, Some("wrong"), false).await?,
        Err("Invalid claim token")
    );

    app.travel(3.minutes());
    assert_eq!(
        claims::claim(adventure.id, Some("secret"), false).await?,
        Err("Claim token has expired")
    );
    assert_eq!(adventure.fresh().await?.unwrap().current_clue_claim_token, None);

    Ok(())
}

#[laravel::test]
async fn claims_need_a_current_clue(_app: Application) -> laravel::Result<()> {
    let (mut adventure, _) = adventure_on_hunt(1).await?;
    update!(adventure {
        current_clue_id: None::<i64>
    })
    .await?;

    assert_eq!(
        claims::claim(adventure.id, Some("secret"), false).await?,
        Err("No clue to solve")
    );

    Ok(())
}

#[laravel::test]
async fn admins_can_force_a_claim_without_a_token(_app: Application) -> laravel::Result<()> {
    let (mut adventure, clues) = adventure_on_hunt(1).await?;
    with_token(&mut adventure, "secret").await?;

    assert_eq!(claims::claim(adventure.id, Some("wrong"), true).await?, Ok(()));

    let adventure = adventure.fresh().await?.unwrap();
    assert_eq!(*adventure.solved_clue_ids, vec![clues[0].id]);
    assert_eq!(adventure.status, AdventureStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn sequential_claims_complete_the_adventure(_app: Application) -> laravel::Result<()> {
    let (mut adventure, clues) = adventure_on_hunt(3).await?;

    for _ in 0..3 {
        with_token(&mut adventure, "secret").await?;
        assert_eq!(claims::claim(adventure.id, Some("secret"), false).await?, Ok(()));
        adventure.refresh().await?;
    }

    assert_eq!(
        *adventure.solved_clue_ids,
        clues.iter().map(|c| c.id).collect::<Vec<_>>()
    );
    assert_eq!(adventure.status, AdventureStatus::Completed);
    assert!(adventure.all_clues_solved().await?);

    Ok(())
}

#[laravel::test]
async fn claims_are_shared_with_teammates_on_the_same_hunt(_app: Application) -> laravel::Result<()> {
    let (adventure, clues) = adventure_on_hunt(2).await?;
    let player = User::find_or_fail(adventure.user_id).await?;
    let teammate = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let team = Team::factory().create().await?;
    team.members().attach([&player, &teammate]).await?;

    let teammate_adventure = create!(Adventure {
        user: &teammate,
        hunt_id: adventure.hunt_id,
        current_clue_id: clues[0].id,
    })
    .await?;
    let stranger_adventure = create!(Adventure {
        user: &stranger,
        hunt_id: adventure.hunt_id,
        current_clue_id: clues[0].id,
    })
    .await?;

    claims::claim(adventure.id, None, true).await?.unwrap();

    let teammate_adventure = teammate_adventure.fresh().await?.unwrap();
    assert_eq!(*teammate_adventure.solved_clue_ids, vec![clues[0].id]);
    assert_eq!(teammate_adventure.current_clue_id, Some(clues[1].id));
    assert!(stranger_adventure.fresh().await?.unwrap().solved_clue_ids.is_empty());

    claims::claim(adventure.id, None, true).await?.unwrap();

    let teammate_adventure = teammate_adventure.fresh().await?.unwrap();
    assert_eq!(teammate_adventure.status, AdventureStatus::Completed);
    assert_eq!(teammate_adventure.current_clue_id, None);

    Ok(())
}

// --- Hints ---

async fn adventure_with_hints(hints: &[&str]) -> laravel::Result<Adventure> {
    let hunt = Hunt::factory().approved().create().await?;
    let clue = Clue::factory().with_hints(hints).create().hunt(&hunt).await?;

    create!(Adventure::factory() { hunt: &hunt, current_clue_id: clue.id }).await
}

#[laravel::test]
async fn a_hint_is_revealed_and_counted(_app: Application) -> laravel::Result<()> {
    let mut adventure = adventure_with_hints(&["North", "Red door"]).await?;

    let hints::HintOutcome::Revealed { hint, .. } = hints::reveal(&mut adventure).await? else {
        panic!("expected a hint");
    };

    assert!(["North", "Red door"].contains(&hint.as_str()));
    assert_eq!(adventure.hints_used, 1);
    assert_eq!(*adventure.revealed_hints, vec![hint]);
    assert!(adventure.last_hint_revealed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn hints_have_a_30_minute_cooldown(app: Application) -> laravel::Result<()> {
    let mut adventure = adventure_with_hints(&["North", "Red door"]).await?;
    app.freeze_second();

    let first = hints::reveal(&mut adventure).await?;
    let hints::HintOutcome::Revealed {
        next_hint_available_at, ..
    } = first
    else {
        panic!("expected a hint");
    };
    let expected: laravel::time::Timestamp = (laravel::now() + 30.minutes()).into();
    assert_eq!(next_hint_available_at, expected);

    app.travel(10.minutes());
    let hints::HintOutcome::CoolingDown { remaining_seconds, .. } = hints::reveal(&mut adventure).await? else {
        panic!("expected a cooldown");
    };
    assert_eq!(remaining_seconds, 20 * 60);
    assert_eq!(adventure.hints_used, 1);

    app.travel(20.minutes());
    let hints::HintOutcome::Revealed { hint, .. } = hints::reveal(&mut adventure).await? else {
        panic!("expected a second hint");
    };
    assert_eq!(adventure.hints_used, 2);
    assert_eq!(adventure.revealed_hints.len(), 2);
    assert_ne!(adventure.revealed_hints[0], hint, "hints never repeat");

    app.travel(31.minutes());
    assert!(matches!(
        hints::reveal(&mut adventure).await?,
        hints::HintOutcome::AllRevealed
    ));

    Ok(())
}

#[laravel::test]
async fn hints_need_a_clue_with_hints(_app: Application) -> laravel::Result<()> {
    let mut without_hints = adventure_with_hints(&[]).await?;
    let mut without_clue = adventure_with_hints(&["North"]).await?;
    update!(without_clue {
        current_clue_id: None::<i64>,
        status: AdventureStatus::Completed
    })
    .await?;

    assert!(matches!(
        hints::reveal(&mut without_hints).await?,
        hints::HintOutcome::Unavailable("No hints available for this clue")
    ));
    assert!(matches!(
        hints::reveal(&mut without_clue).await?,
        hints::HintOutcome::Unavailable("No current clue available")
    ));

    Ok(())
}

#[laravel::test]
async fn revealed_hints_are_remembered_across_clues(_app: Application) -> laravel::Result<()> {
    let mut adventure = adventure_with_hints(&["Only one"]).await?;
    update!(adventure {
        revealed_hints: Json(vec!["Only one".to_owned()])
    })
    .await?;

    assert!(matches!(
        hints::reveal(&mut adventure).await?,
        hints::HintOutcome::AllRevealed
    ));

    Ok(())
}
