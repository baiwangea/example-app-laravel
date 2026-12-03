use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn guests_can_view_the_register_page(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@laravel.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await;

    response
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "name": "Taylor Otwell",
            "email": "taylor@laravel.com",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@laravel.com" }).await?;

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@laravel.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_invalid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/dashboard")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_are_redirected_away_from_guest_pages(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
