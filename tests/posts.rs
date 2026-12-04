use app::models::{PersonalAccessToken, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_posts(app: Application) {
    app.get("/api/v1/posts").await.assert_unauthorized();
}

#[laravel::test]
async fn users_can_create_and_list_their_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;

    let response = app
        .post("/api/v1/posts")
        .token(&token)
        .json(json!({
            "title": "Hello API",
            "body": "Enterprise-ready post body.",
        }))
        .await;

    response.assert_created();
    assert_eq!(response.json()["title"], "Hello API");
    assert_eq!(response.json()["published"], false);

    create!(Post::factory() {
        user: &user,
        title: "Draft Two",
        body: "Second",
    })
    .await?;

    let other = User::factory().create().await?;
    create!(Post::factory() {
        user: &other,
        title: "Someone Else",
        body: "Hidden",
    })
    .await?;

    let list = app.get("/api/v1/posts").token(&token).await;
    list.assert_ok();
    assert_eq!(list.json()["data"].as_array().unwrap().len(), 2);
    assert!(
        list.json()["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|post| post["title"] != "Someone Else")
    );

    Ok(())
}

#[laravel::test]
async fn users_can_filter_posts_by_published_state(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;

    create!(Post::factory() {
        user: &user,
        title: "Draft",
        body: "Nope",
    })
    .await?;
    create!(Post::factory().published() {
        user: &user,
        title: "Live",
        body: "Yes",
    })
    .await?;

    let published = app
        .get("/api/v1/posts?published=true")
        .token(&token)
        .await;
    published.assert_ok();

    assert_eq!(published.json()["data"].as_array().unwrap().len(), 1);
    assert_eq!(published.json()["data"][0]["title"], "Live");

    Ok(())
}

#[laravel::test]
async fn users_can_update_and_delete_their_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;
    let post = create!(Post::factory() {
        user: &user,
        title: "Original",
        body: "Body",
    })
    .await?;

    app.patch(format!("/api/v1/posts/{}", post.id))
        .token(&token)
        .json(json!({ "title": "Updated" }))
        .await
        .assert_ok()
        .assert_json_path("title", "Updated")
        .assert_json_path("body", "Body");

    app.delete(format!("/api/v1/posts/{}", post.id))
        .token(&token)
        .await
        .assert_no_content();

    app.assert_model_missing(&post).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_view_or_mutate_another_users_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;
    let other = User::factory().create().await?;
    let post = create!(Post::factory() {
        user: &other,
        title: "Secret",
        body: "Nope",
    })
    .await?;

    app.get(format!("/api/v1/posts/{}", post.id))
        .token(&token)
        .await
        .assert_not_found();

    app.patch(format!("/api/v1/posts/{}", post.id))
        .token(&token)
        .json(json!({ "title": "Hacked" }))
        .await
        .assert_not_found();

    app.delete(format!("/api/v1/posts/{}", post.id))
        .token(&token)
        .await
        .assert_not_found();

    app.assert_model_exists(&post).await;

    Ok(())
}

#[laravel::test]
async fn users_can_publish_and_unpublish_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;
    let post = create!(Post::factory() {
        user: &user,
        title: "Soon",
        body: "Draft",
    })
    .await?;

    app.post(format!("/api/v1/posts/{}/publication", post.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("published", true);

    app.delete(format!("/api/v1/posts/{}/publication", post.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("published", false);

    Ok(())
}

#[laravel::test]
async fn creating_a_post_validates_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token_for(&user).await?;

    app.post("/api/v1/posts")
        .token(&token)
        .json(json!({ "title": "", "body": "" }))
        .await
        .assert_invalid(&["title", "body"]);

    Ok(())
}

async fn issue_token_for(user: &User) -> laravel::Result<String> {
    let plain = PersonalAccessToken::generate_plain();

    create!(PersonalAccessToken {
        user,
        name: "Test",
        token: PersonalAccessToken::hash(&plain),
    })
    .await?;

    Ok(plain)
}
