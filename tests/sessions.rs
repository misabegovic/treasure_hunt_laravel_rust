use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn users_log_in_with_their_email_in_any_case(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "player@example.com", password: "secret123" }).await?;

    app.post("/login")
        .form([("email", "Player@Example.com"), ("password", "secret123")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn signing_in_greets_the_player(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "player@example.com", password: "secret123" }).await?;

    app.post("/login")
        .form([("email", "player@example.com"), ("password", "secret123")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard")
        .flash("notice", "Welcome back!");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "player@example.com", password: "secret123" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", "player@example.com"), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Invalid email or password")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) {
    for _ in 0..10 {
        app.post("/login")
            .from("/login")
            .form([("email", "nobody@example.com"), ("password", "wrong")])
            .await
            .assert_invalid_messages(&[("email", "Invalid email or password")]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", "nobody@example.com"), ("password", "wrong")])
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts. Please try again later.")]);
}

#[laravel::test]
async fn signed_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn every_page_shares_the_player_and_their_team(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { first_name: "Ada", last_name: "Lovelace", email: "ada@example.com" }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.name", "Ada Lovelace")
        .equals("auth.user.email", "ada@example.com")
        .equals("auth.user.admin", false)
        .equals("auth.team", json!(null))
        .equals("conference.city", "Vienna");

    app.get("/").await.assert_inertia().equals("auth.user", json!(null));

    Ok(())
}
