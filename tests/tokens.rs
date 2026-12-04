use app::models::{PersonalAccessToken, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_issue_an_api_token(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/api/v1/tokens")
        .json(json!({
            "email": user.email,
            "password": "password",
            "name": "CI",
        }))
        .await;

    response.assert_created();

    let body = response.json();
    let plain = body["token"].as_str().unwrap();
    assert!(plain.starts_with("pat_"));
    assert_eq!(body["access_token"]["name"], "CI");

    app.assert_database_count("personal_access_tokens", 1).await;

    app.get("/api/v1/me")
        .token(plain)
        .await
        .assert_ok()
        .assert_json(json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
        }));

    Ok(())
}

#[laravel::test]
async fn issuing_a_token_rejects_invalid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/api/v1/tokens")
        .json(json!({
            "email": user.email,
            "password": "wrong-password",
            "name": "CI",
        }))
        .await
        .assert_invalid(&["email"]);

    app.assert_database_count("personal_access_tokens", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_list_and_revoke_their_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let plain = issue_token_for(&user, "Mobile").await?;
    let other = User::factory().create().await?;
    let _other_plain = issue_token_for(&other, "Other").await?;

    let listed = app.get("/api/v1/tokens").token(&plain).await;
    listed.assert_ok();
    assert_eq!(listed.json().as_array().unwrap().len(), 1);

    let token = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .first_or_fail()
        .await?;

    app.delete(format!("/api/v1/tokens/{}", token.id))
        .token(&plain)
        .await
        .assert_no_content();

    app.assert_database_missing(
        "personal_access_tokens",
        json!({ "id": token.id }),
    )
    .await;

    app.get("/api/v1/me").token(&plain).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn users_cannot_revoke_another_users_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let plain = issue_token_for(&user, "Mine").await?;
    let other = User::factory().create().await?;
    let other_token = create!(PersonalAccessToken::factory() { user: &other, name: "Theirs" }).await?;

    app.delete(format!("/api/v1/tokens/{}", other_token.id))
        .token(&plain)
        .await
        .assert_not_found();

    app.assert_model_exists(&other_token).await;

    Ok(())
}

async fn issue_token_for(user: &User, name: &str) -> laravel::Result<String> {
    let plain = PersonalAccessToken::generate_plain();

    create!(PersonalAccessToken {
        user,
        name,
        token: PersonalAccessToken::hash(&plain),
    })
    .await?;

    Ok(plain)
}
