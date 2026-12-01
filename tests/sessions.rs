use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_ok().assert_see("Sign in.");
}

#[laravel::test]
async fn users_log_in_with_their_email_in_any_case(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "player@example.com", password: "secret123" }).await?;

    app.post("/login")
        .form([("email", "Player@Example.com"), ("password", "secret123")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_has("notice", "Welcome back!")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "player@example.com", password: "secret123" }).await?;

    app.post("/login")
        .form([("email", "player@example.com"), ("password", "wrong")])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("alert", "Invalid email or password")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) {
    for _ in 0..10 {
        app.post("/login")
            .form([("email", "nobody@example.com"), ("password", "wrong")])
            .await
            .assert_session_has("alert", "Invalid email or password");
    }

    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "wrong")])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("alert", "Too many login attempts. Please try again later.");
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
        .assert_session_has("notice", "Logged out successfully")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_layout_shows_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { first_name: "Ada", last_name: "Lovelace" }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Ada Lovelace")
        .assert_see("Logout")
        .assert_dont_see(">Admin<");

    Ok(())
}
