use app::models::{Adventure, AdventureStatus, Clue, Difficulty, Hunt, HuntStatus, Location, Team, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

#[laravel::test]
async fn only_admins_reach_the_admin_area(app: Application) -> laravel::Result<()> {
    let player = User::factory().create().await?;

    app.get("/admin").await.assert_redirect_to("/login");
    app.get("/admin/hunts")
        .acting_as(&player)
        .await
        .assert_redirect_to("/")
        .assert_session_has("alert", "You must be an admin to access this page.");
    app.get("/admin")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_see("Dashboard");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_everything(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    Hunt::factory().approved().create().await?;
    create!(Location::factory() { tags: laravel::db::Json(vec!["park".to_owned(), "view".to_owned()]) }).await?;
    create!(User::factory() { flagged_at: laravel::now(), flag_reason: "Teleporting" }).await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Approved: <strong>1</strong>")
        .assert_see("Unique Tags: <strong>2</strong>")
        .assert_see("Flagged Users (1)")
        .assert_see("Teleporting");

    Ok(())
}

#[laravel::test]
async fn admins_manage_locations(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/admin/locations/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("New Location");
    app.post("/admin/locations")
        .acting_as(&admin)
        .form([
            ("name", "Stephansdom"),
            ("lat", "48.2085"),
            ("long", "16.3731"),
            ("country", "Austria"),
            ("city", "Vienna"),
            ("difficulty", "medium"),
            ("unlock_radius", "60"),
            ("description", ""),
            ("reasoning", ""),
            ("tag_list", "church, landmark ,"),
        ])
        .await
        .assert_redirect()
        .assert_session_has("notice", "Location was successfully created.");

    let mut location = Location::first_where(Location::name.eq("Stephansdom")).await?.unwrap();
    assert_eq!(location.difficulty, Difficulty::Medium);
    assert_eq!(location.unlock_radius, Some(60));
    assert_eq!(location.description, None);
    assert_eq!(*location.tags, vec!["church", "landmark"]);

    let path = format!("/admin/locations/{}", location.id);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("church")
        .assert_see("60 meters");
    app.get(format!("{path}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("church, landmark");

    app.put(&path)
        .acting_as(&admin)
        .form([
            ("name", "St. Stephen's"),
            ("lat", "48.2085"),
            ("long", "16.3731"),
            ("country", "Austria"),
            ("city", "Vienna"),
            ("difficulty", "easy"),
            ("tag_list", ""),
        ])
        .await
        .assert_redirect_to(&path);
    location.refresh().await?;
    assert_eq!(location.name, "St. Stephen's");
    assert!(location.tags.is_empty());

    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/locations");
    app.assert_model_missing(&location).await;

    Ok(())
}

#[laravel::test]
async fn location_coordinates_must_be_valid(app: Application) -> laravel::Result<()> {
    app.post("/admin/locations")
        .acting_as(&admin().await?)
        .from("/admin/locations/create")
        .form([
            ("name", ""),
            ("lat", "91"),
            ("long", "-181"),
            ("country", "Austria"),
            ("city", "Vienna"),
            ("difficulty", "easy"),
            ("unlock_radius", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "lat", "long", "unlock_radius"]);

    assert_eq!(Location::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn admins_manage_hunts(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/admin/hunts")
        .acting_as(&admin)
        .form([
            ("name", "Imperial Route"),
            ("description", "Follow the Habsburgs."),
            ("status", "approved"),
            ("difficulty", "challenging"),
            ("hunt_type", "reward"),
            ("language", "en"),
            ("estimated_duration_min", "90"),
            ("tag_list", "history"),
            ("completion_message", ""),
            ("treasure_location", "Behind the desk"),
            ("treasure_access_code", "RUBY-42"),
            ("treasure_hint", ""),
        ])
        .await
        .assert_redirect()
        .assert_session_has("notice", "Hunt was successfully created.");

    let hunt = Hunt::first_where(Hunt::name.eq("Imperial Route")).await?.unwrap();
    assert_eq!(hunt.status, HuntStatus::Approved);
    assert_eq!(hunt.estimated_duration_min, Some(90));
    assert_eq!(hunt.treasure_access_code.as_deref(), Some("RUBY-42"));

    let path = format!("/admin/hunts/{}", hunt.id);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Endgame / Treasure")
        .assert_see("RUBY-42")
        .assert_see("Mark as Claimed");
    app.get(format!("{path}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Update Hunt");
    app.get("/admin/hunts")
        .acting_as(&admin)
        .await
        .assert_see("Imperial Route");

    app.post("/admin/hunts")
        .acting_as(&admin)
        .from("/admin/hunts/create")
        .form([
            ("name", ""),
            ("status", "approved"),
            ("difficulty", "easy"),
            ("hunt_type", "for_fun"),
            ("language", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "language"]);

    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/hunts");
    app.assert_model_missing(&hunt).await;

    Ok(())
}

#[laravel::test]
async fn treasures_can_be_marked_claimed_and_available(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let hunt = Hunt::factory().with_treasure().create().await?;
    let path = format!("/admin/hunts/{}/treasure_claim", hunt.id);

    app.post(&path).acting_as(&admin).await.assert_redirect();
    let claimed = hunt.fresh().await?.unwrap();
    assert!(claimed.treasure_claimed_at.is_some());
    assert_eq!(claimed.treasure_claimed_by.as_deref(), Some("Admin"));

    app.delete(&path).acting_as(&admin).await.assert_redirect();
    assert!(hunt.fresh().await?.unwrap().treasure_claimed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn treasure_photos_are_uploaded_and_shown_only_to_finishers(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = admin().await?;
    let hunt = Hunt::factory().with_treasure().create().await?;

    app.put(format!("/admin/hunts/{}", hunt.id))
        .acting_as(&admin)
        .attach("treasure_image", Attachment::fake_image("chest.png", 40, 40))
        .form([
            ("name", hunt.name.as_str()),
            ("status", "approved"),
            ("difficulty", "easy"),
            ("hunt_type", "for_fun"),
            ("language", "en"),
            ("treasure_location", "Behind the desk"),
        ])
        .await
        .assert_redirect();

    let path = hunt.fresh().await?.unwrap().treasure_image_path.expect("stored image");
    disk.assert_exists(&path).await;

    let image = format!("/hunts/{}/treasure_image", hunt.id);
    let player = User::factory().create().await?;
    let finisher = User::factory().create().await?;
    let teammate = User::factory().create().await?;
    Team::factory()
        .create()
        .await?
        .members()
        .attach([&finisher, &teammate])
        .await?;
    create!(Adventure {
        user: &finisher,
        hunt: &hunt,
        status: AdventureStatus::Completed
    })
    .await?;

    app.get(&image).acting_as(&admin).await.assert_ok();
    app.get(&image).acting_as(&finisher).await.assert_ok();
    app.get(&image).acting_as(&teammate).await.assert_ok();
    app.get(&image).acting_as(&player).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_manage_clues(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let hunt = Hunt::factory().create().await?;
    let location = create!(Location::factory() { name: "Hofburg" }).await?;

    app.get(format!("/admin/clues/create?hunt_id={}", hunt.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see(&format!("<option value=\"{}\" selected>", hunt.id));

    let hunt_id = hunt.id.to_string();
    let location_id = location.id.to_string();
    app.post("/admin/clues")
        .acting_as(&admin)
        .form([
            ("hunt_id", hunt_id.as_str()),
            ("location_id", location_id.as_str()),
            ("title", "Palace of Emperors"),
            ("riddle", "Six centuries of power."),
            ("difficulty", "hard"),
            ("hints", "Horses dance nearby, Look for the dome"),
            ("fun_fact", "It has 2,600 rooms."),
        ])
        .await
        .assert_redirect()
        .assert_session_has("notice", "Clue was successfully created.");

    let clue = Clue::first_where(Clue::hunt_id.eq(hunt.id)).await?.unwrap();
    assert_eq!(*clue.hints, vec!["Horses dance nearby", "Look for the dome"]);
    assert_eq!(clue.difficulty, Difficulty::Hard);

    app.get(format!("/admin/clues/{}", clue.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Palace of Emperors")
        .assert_see("Horses dance nearby")
        .assert_see("Hofburg");
    app.get(format!("/admin/clues?hunt_id={}", hunt.id))
        .acting_as(&admin)
        .await
        .assert_see("Six centuries");

    app.post("/admin/clues")
        .acting_as(&admin)
        .from("/admin/clues/create")
        .form([
            ("hunt_id", hunt_id.as_str()),
            ("location_id", location_id.as_str()),
            ("difficulty", "easy"),
        ])
        .await
        .assert_invalid_messages(&[("location_id", "already has a clue at this location")]);

    app.put(format!("/admin/clues/{}", clue.id))
        .acting_as(&admin)
        .form([
            ("hunt_id", hunt_id.as_str()),
            ("location_id", location_id.as_str()),
            ("difficulty", "easy"),
            ("hints", ""),
        ])
        .await
        .assert_redirect_to(format!("/admin/clues/{}", clue.id));
    assert!(clue.fresh().await?.unwrap().hints.is_empty());

    app.delete(format!("/admin/clues/{}", clue.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/clues");
    app.assert_model_missing(&clue).await;

    Ok(())
}

#[laravel::test]
async fn admins_register_attendees_with_generated_passwords(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let response = app
        .post("/admin/attendees")
        .acting_as(&admin)
        .form([
            ("first_name", "Ada"),
            ("last_name", "Lovelace"),
            ("email", "Ada@Example.com"),
        ])
        .await;
    response.assert_redirect_to("/admin/attendees");

    let user = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();
    assert_eq!(user.display_name(), "Ada Lovelace");
    assert!(!user.admin);

    response.assert_session_present("notice");

    app.get("/admin/attendees")
        .acting_as(&admin)
        .await
        .assert_see("ada@example.com")
        .assert_see("Ada Lovelace");

    app.post("/admin/attendees")
        .acting_as(&admin)
        .from("/admin/attendees/create")
        .form([("email", "ada@example.com")])
        .await
        .assert_invalid(&["email"]);
    app.post("/admin/attendees")
        .acting_as(&admin)
        .from("/admin/attendees/create")
        .form([("email", "not-an-email")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn new_attendees_can_log_in_with_the_generated_password(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let response = app
        .post("/admin/attendees")
        .acting_as(&admin)
        .form([("email", "grace@example.com")])
        .await;
    let mut password = String::new();
    response.assert_session_where("notice", |notice: String| {
        password = notice.rsplit("Password: ").next().unwrap().to_owned();
        notice.starts_with("Attendee grace@example.com created.")
    });
    assert_eq!(password.len(), 10);

    app.post("/login")
        .form([("email", "grace@example.com"), ("password", password.as_str())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn attendees_are_imported_in_bulk(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/admin/attendees/import")
        .acting_as(&admin)
        .form([(
            "emails",
            "alice@example.com\nBob@example.com, alice@example.com;taken@example.com\n\nnope",
        )])
        .await
        .assert_ok()
        .assert_see("Created (2)")
        .assert_see("alice@example.com")
        .assert_see("bob@example.com")
        .assert_see("Errors (2)")
        .assert_see("taken@example.com")
        .assert_see("nope");

    assert!(User::first_where(User::email.eq("bob@example.com")).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn admins_remove_attendees_but_not_admins(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let other_admin = User::factory().admin().create().await?;
    let attendee = User::factory().create().await?;

    app.delete(format!("/admin/attendees/{}", attendee.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/attendees")
        .assert_session_has("notice", "Attendee removed.");
    app.assert_model_missing(&attendee).await;

    app.delete(format!("/admin/attendees/{}", other_admin.id))
        .acting_as(&admin)
        .await
        .assert_session_has("alert", "Cannot delete admin users.");
    app.assert_model_exists(&other_admin).await;

    Ok(())
}

#[laravel::test]
async fn admins_unflag_attendees(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let flagged = create!(User::factory() {
        first_name: "Speedy",
        last_name: None::<String>,
        flagged_at: laravel::now(),
        flag_reason: "Teleporting",
    })
    .await?;

    app.post(format!("/admin/attendees/{}/unflag", flagged.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin")
        .assert_session_has("notice", "Speedy unflagged.");

    let flagged = flagged.fresh().await?.unwrap();
    assert!(flagged.flagged_at.is_none() && flagged.flag_reason.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_see_teams_and_their_progress(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = create!(User::factory() { email: "member@example.com" }).await?;
    let team = create!(Team::factory() { name: "Gemstones", invite_code: "GEM123" }).await?;
    team.members().attach(&member).await?;
    let hunt = create!(Hunt::factory() { name: "Imperial Route" }).await?;
    create!(Clue::factory() { hunt: &hunt }).await?;
    create!(Adventure {
        user: &member,
        hunt: &hunt,
        status: AdventureStatus::Completed
    })
    .await?;

    app.get("/admin/teams")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Gemstones")
        .assert_see("GEM123");
    app.get(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("member@example.com")
        .assert_see("Imperial Route")
        .assert_see("Completed");

    Ok(())
}
