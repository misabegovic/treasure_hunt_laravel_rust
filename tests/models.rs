use app::models::{Adventure, AdventureStatus, Clue, Hunt, Location, Team, User, VerificationState};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn hunt_with_clues(count: usize) -> laravel::Result<(Hunt, Vec<Clue>)> {
    let hunt = Hunt::factory().approved().create().await?;
    let mut clues = Vec::new();
    for _ in 0..count {
        clues.push(create!(Clue::factory() { hunt: &hunt }).await?);
    }

    Ok((hunt, clues))
}

#[laravel::test]
async fn ensure_current_clue_keeps_an_assigned_clue(_app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues(2).await?;
    let mut adventure = create!(Adventure::factory() { hunt: &hunt, current_clue_id: clues[1].id }).await?;

    assert!(adventure.ensure_current_clue().await?);
    assert_eq!(adventure.current_clue_id, Some(clues[1].id));

    Ok(())
}

#[laravel::test]
async fn ensure_current_clue_assigns_the_first_unsolved_clue(_app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues(3).await?;
    let mut adventure = create!(Adventure::factory() {
        hunt: &hunt,
        solved_clue_ids: Json(vec![clues[0].id]),
    })
    .await?;

    assert!(adventure.ensure_current_clue().await?);
    assert_eq!(adventure.current_clue_id, Some(clues[1].id));
    assert_eq!(adventure.fresh().await?.unwrap().current_clue_id, Some(clues[1].id));

    Ok(())
}

#[laravel::test]
async fn ensure_current_clue_ignores_finished_adventures(_app: Application) -> laravel::Result<()> {
    let (hunt, _) = hunt_with_clues(1).await?;
    let mut adventure = create!(Adventure::factory() { hunt: &hunt, status: AdventureStatus::Completed }).await?;

    assert!(!adventure.ensure_current_clue().await?);
    assert_eq!(adventure.current_clue_id, None);

    Ok(())
}

#[laravel::test]
async fn clues_are_solved_in_order_until_the_adventure_completes(_app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues(3).await?;
    let mut adventure = create!(Adventure::factory() { hunt: &hunt, current_clue_id: clues[0].id }).await?;

    assert!(!adventure.all_clues_solved().await?);

    assert!(adventure.solve_current_clue().await?);
    assert_eq!(*adventure.solved_clue_ids, vec![clues[0].id]);
    assert_eq!(adventure.current_clue_id, Some(clues[1].id));
    assert_eq!(adventure.status, AdventureStatus::InProgress);

    adventure.solve_current_clue().await?;
    adventure.solve_current_clue().await?;

    assert_eq!(
        *adventure.solved_clue_ids,
        clues.iter().map(|c| c.id).collect::<Vec<_>>()
    );
    assert_eq!(adventure.current_clue_id, None);
    assert_eq!(adventure.status, AdventureStatus::Completed);
    assert!(adventure.all_clues_solved().await?);

    Ok(())
}

#[laravel::test]
async fn solving_without_a_current_clue_does_nothing(_app: Application) -> laravel::Result<()> {
    let (hunt, _) = hunt_with_clues(1).await?;
    let mut adventure = create!(Adventure::factory() { hunt: &hunt }).await?;

    assert!(!adventure.solve_current_clue().await?);
    assert!(adventure.solved_clue_ids.is_empty());

    Ok(())
}

#[laravel::test]
async fn only_one_adventure_per_hunt_can_be_in_progress(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let hunt = Hunt::factory().create().await?;

    create!(Adventure {
        user: &user,
        hunt: &hunt
    })
    .await?;
    assert!(
        create!(Adventure {
            user: &user,
            hunt: &hunt
        })
        .await
        .is_err()
    );

    create!(Adventure {
        user: &user,
        hunt: &hunt,
        status: AdventureStatus::Completed
    })
    .await?;
    create!(Adventure {
        user: &user,
        hunt: &hunt,
        status: AdventureStatus::Completed
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn deleting_a_hunt_deletes_its_clues_and_adventures(app: Application) -> laravel::Result<()> {
    let (hunt, clues) = hunt_with_clues(1).await?;
    let adventure = create!(Adventure::factory() { hunt: &hunt, current_clue_id: clues[0].id }).await?;

    hunt.delete().await?;

    app.assert_model_missing(&clues[0]).await;
    app.assert_model_missing(&adventure).await;

    Ok(())
}

#[laravel::test]
async fn a_first_claim_initializes_the_player_average(_app: Application) -> laravel::Result<()> {
    let mut location = Location::factory().create().await?;

    location.record_player_claim(48.21, 16.37).await?;

    assert_eq!(location.usage_count, 1);
    assert_eq!(location.avg_player_lat, Some(48.21));
    assert_eq!(location.avg_player_lng, Some(16.37));

    Ok(())
}

#[laravel::test]
async fn later_claims_use_a_weighted_average(_app: Application) -> laravel::Result<()> {
    let mut location = create!(Location::factory() {
        avg_player_lat: 48.0,
        avg_player_lng: 16.0,
        usage_count: 1,
    })
    .await?;

    location.record_player_claim(49.0, 17.0).await?;

    assert!((location.avg_player_lat.unwrap() - 48.2).abs() < 1e-9);
    assert!((location.avg_player_lng.unwrap() - 16.2).abs() < 1e-9);
    assert_eq!(location.usage_count, 2);

    Ok(())
}

#[laravel::test]
async fn confidence_grows_after_five_claims_and_is_capped(_app: Application) -> laravel::Result<()> {
    let mut location = create!(Location::factory() {
        avg_player_lat: 48.0,
        avg_player_lng: 16.0,
        usage_count: 4,
        confidence_score: 0.5,
    })
    .await?;

    location.record_player_claim(48.0, 16.0).await?;
    assert!((location.confidence_score - 0.55).abs() < 1e-9);

    update!(location { confidence_score: 0.89 }).await?;
    location.record_player_claim(48.0, 16.0).await?;
    assert!((location.confidence_score - 0.94).abs() < 1e-9);

    location.record_player_claim(48.0, 16.0).await?;
    assert!((location.confidence_score - 0.94).abs() < 1e-9);

    Ok(())
}

#[laravel::test]
async fn ten_claims_auto_verify_generated_locations_only(_app: Application) -> laravel::Result<()> {
    let mut generated = create!(Location::factory() {
        avg_player_lat: 48.0,
        avg_player_lng: 16.0,
        usage_count: 9,
    })
    .await?;
    let mut verified = create!(Location::factory() {
        avg_player_lat: 48.0,
        avg_player_lng: 16.0,
        usage_count: 9,
        verification_state: VerificationState::HumanVerified,
    })
    .await?;

    generated.record_player_claim(48.0, 16.0).await?;
    verified.record_player_claim(48.0, 16.0).await?;

    assert_eq!(generated.verification_state, VerificationState::AutoVerified);
    assert_eq!(verified.verification_state, VerificationState::HumanVerified);

    Ok(())
}

#[laravel::test]
async fn within_radius_uses_the_unlock_radius_or_200_meters(_app: Application) -> laravel::Result<()> {
    let default_radius = create!(Location::factory() { unlock_radius: None::<i32> }).await?;
    let tight = create!(Location::factory() { unlock_radius: 10 }).await?;

    // About 111 m north of the default factory coordinates...
    assert!(default_radius.is_within_radius(48.2092, 16.3738));
    assert!(!tight.is_within_radius(48.2092, 16.3738));
    assert!(!default_radius.is_within_radius(48.3, 16.3738));

    Ok(())
}

#[laravel::test]
async fn display_name_prefers_names_over_the_email(_app: Application) -> laravel::Result<()> {
    let named = create!(User::factory() { first_name: "Ada", last_name: "Lovelace" }).await?;
    let first_only = create!(User::factory() { first_name: "Ada", last_name: None::<String> }).await?;
    let anonymous = create!(User::factory() {
        email: "grace@example.com",
        first_name: None::<String>,
        last_name: None::<String>,
    })
    .await?;

    assert_eq!(named.display_name(), "Ada Lovelace");
    assert_eq!(first_only.display_name(), "Ada");
    assert_eq!(anonymous.display_name(), "grace");

    Ok(())
}

#[laravel::test]
async fn a_user_belongs_to_at_most_one_team(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = Team::factory().create().await?;
    let second = Team::factory().create().await?;

    first.members().attach(&user).await?;

    assert_eq!(user.team().await?.map(|team| team.id), Some(first.id));
    assert!(second.members().attach(&user).await.is_err());

    Ok(())
}

#[laravel::test]
async fn team_names_are_unique_regardless_of_case(_app: Application) -> laravel::Result<()> {
    create!(Team {
        name: "Gems",
        invite_code: "ABC123"
    })
    .await?;

    assert!(
        create!(Team {
            name: "GEMS",
            invite_code: "XYZ789"
        })
        .await
        .is_err()
    );

    Ok(())
}
