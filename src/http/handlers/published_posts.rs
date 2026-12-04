use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<Json<PostResource>> {
    user.authorize(PostPolicy::update, &post).await?;
    update!(post { published_at: laravel::now() }).await?;

    Ok(Json(PostResource::from(&post)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<Json<PostResource>> {
    user.authorize(PostPolicy::update, &post).await?;
    update!(post { published_at: None::<Timestamp> }).await?;

    Ok(Json(PostResource::from(&post)))
}
