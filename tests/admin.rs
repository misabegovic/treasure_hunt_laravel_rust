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
    app.get("/admin/hunts").acting_as(&player).await.assert_forbidden();
    app.get("/admin")
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard");

    Ok(())
}

#[laravel::test]
async fn admin_pages_are_hidden_from_search_engines(app: Application) -> laravel::Result<()> {
    app.get("/admin/hunts")
        .acting_as(&admin().await?)
        .await
        .assert_head()
        .meta("robots", "noindex, nofollow");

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
        .assert_inertia()
        .equals("stats.hunts_approved", 1)
        .equals("stats.locations_tags", 2)
        .equals("stats.users_flagged", 1)
        .equals("flagged_users.0.flag_reason", "Teleporting");

    Ok(())
}

#[laravel::test]
async fn admins_manage_locations(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/admin/locations/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Locations/Form");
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
            ("tag_list", "church, landmark ,"),
        ])
        .await
        .assert_redirect();

    let mut location = Location::first_where(Location::name.eq("Stephansdom")).await?.unwrap();
    assert_eq!(location.difficulty, Difficulty::Medium);
    assert_eq!(location.unlock_radius, Some(60));
    assert_eq!(location.description, None);
    assert_eq!(*location.tags, vec!["church", "landmark"]);

    let path = format!("/admin/locations/{}", location.id);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Locations/Show")
        .equals("location.tags.0", "church");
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
            ("treasure_location", "Behind the desk"),
            ("treasure_access_code", "RUBY-42"),
        ])
        .await
        .assert_redirect();

    let hunt = Hunt::first_where(Hunt::name.eq("Imperial Route")).await?.unwrap();
    assert_eq!(hunt.status, HuntStatus::Approved);
    assert_eq!(hunt.estimated_duration_min, Some(90));
    assert_eq!(hunt.treasure_access_code.as_deref(), Some("RUBY-42"));

    let path = format!("/admin/hunts/{}", hunt.id);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Hunts/Show")
        .equals("hunt.treasure_access_code", "RUBY-42");
    app.get(format!("{path}/edit"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Hunts/Form")
        .has_count("statuses", 3);
    app.get("/admin/hunts")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("hunts.0.name", "Imperial Route");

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
    let path = format!("/admin/hunts/{}/treasure-claim", hunt.id);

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

    let image = format!("/hunts/{}/treasure-image", hunt.id);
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
        .assert_inertia()
        .component("Admin/Clues/Form")
        .equals("hunt_id", hunt.id)
        .equals("locations.0.label", "Hofburg");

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
        .assert_redirect();

    let clue = Clue::first_where(Clue::hunt_id.eq(hunt.id)).await?.unwrap();
    assert_eq!(*clue.hints, vec!["Horses dance nearby", "Look for the dome"]);
    assert_eq!(clue.difficulty, Difficulty::Hard);

    app.get(format!("/admin/clues/{}", clue.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("clue.title", "Palace of Emperors")
        .equals("location.name", "Hofburg");
    app.get(format!("/admin/clues?hunt_id={}", hunt.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("clues", 1)
        .equals("clues.0.location.name", "Hofburg");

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
async fn admins_register_attendees_and_see_the_password_once(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let page = app
        .post("/admin/attendees")
        .acting_as(&admin)
        .form([
            ("first_name", "Ada"),
            ("last_name", "Lovelace"),
            ("email", "Ada@Example.com"),
        ])
        .follow_redirects()
        .await
        .assert_inertia();
    page.component("Admin/Attendees/Index")
        .flash("credentials.email", "ada@example.com")
        .has_flash("credentials.password")
        .equals("attendees.0.name", "Ada Lovelace");

    let user = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();
    assert!(!user.admin);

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
async fn attendees_are_imported_in_bulk(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/admin/attendees/import")
        .acting_as(&admin)
        .form([(
            "emails",
            "alice@example.com\nBob@example.com, alice@example.com;taken@example.com\n\nnope",
        )])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Admin/Attendees/Import")
        .flash("import.created.0.email", "alice@example.com")
        .flash("import.created.1.email", "bob@example.com")
        .flash("import.failed.0.email", "taken@example.com")
        .flash("import.failed.1.email", "nope");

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
        .assert_redirect_to("/admin/attendees");
    app.assert_model_missing(&attendee).await;

    app.delete(format!("/admin/attendees/{}", other_admin.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("alert", "Cannot delete admin users.");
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

    app.delete(format!("/admin/attendees/{}/flag", flagged.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("notice", "Speedy unflagged.");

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
    let hunt = Hunt::factory().create().name("Imperial Route").await?;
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
        .assert_inertia()
        .equals("teams.0.name", "Gemstones")
        .equals("teams.0.member_count", 1);
    app.get(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("members.0.email", "member@example.com")
        .equals("progress.0.name", "Imperial Route")
        .equals("progress.0.completed", true);

    Ok(())
}
