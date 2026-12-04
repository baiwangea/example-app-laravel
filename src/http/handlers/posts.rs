use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::http::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(required)]
    pub body: Sometimes<String>,
}

#[laravel::query]
pub struct PostFilters {
    pub search: Option<String>,
    pub published: Option<bool>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PostFilters>,
) -> laravel::Result<Json<Paginator<PostResource>>> {
    let posts = Post::query()
        .filter(Post::user_id.eq(user.id))
        .when_some(filters.search.as_deref(), |query, search| {
            query.filter(Post::title.contains(search) | Post::body.contains(search))
        })
        .when_some(filters.published, |query, published| {
            if published {
                query.filter(Post::published_at.is_not_null())
            } else {
                query.filter(Post::published_at.is_null())
            }
        })
        .order_by(Post::id.desc())
        .paginate(15)
        .await?
        .map(|post| PostResource::from(&post));

    Ok(Json(posts))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePost>,
) -> laravel::Result<Created<PostResource>> {
    let post = create!(Post { user: &user, ..input }).await?;

    Ok(Created(PostResource::from(&post)))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Json<PostResource>> {
    user.authorize(PostPolicy::view, &post).await?;

    Ok(Json(PostResource::from(&post)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<UpdatePost>,
) -> laravel::Result<Json<PostResource>> {
    user.authorize(PostPolicy::update, &post).await?;
    update!(post { ..input }).await?;

    Ok(Json(PostResource::from(&post)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<NoContent> {
    user.authorize(PostPolicy::delete, &post).await?;
    post.delete().await?;

    Ok(NoContent)
}
