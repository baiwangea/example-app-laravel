use laravel::auth::Authenticated;
use laravel::hash::{self, Password};
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::resources::{IssuedTokenResource, TokenResource};
use crate::models::{PersonalAccessToken, PersonalAccessTokenPolicy, User};

#[laravel::input]
#[validate(anyone)]
pub struct IssueToken {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Vec<TokenResource>>> {
    let tokens = user
        .personal_access_tokens()
        .order_by(PersonalAccessToken::id.desc())
        .get()
        .await?;

    Ok(Json(tokens.iter().map(TokenResource::from).collect()))
}

pub async fn store(issue: ValidRequest<IssueToken>) -> laravel::Result<Created<IssuedTokenResource>> {
    let limit = Limit::per_minute(5);
    let key = format!("api-tokens:{}|{}", issue.email.to_lowercase(), issue.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = User::first_where(User::email.eq(&issue.email)).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    if !hash::check(&issue.password, &user.password).await {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    }

    rate_limit::clear(&key).await?;

    let plain = PersonalAccessToken::generate_plain();
    let token = create!(PersonalAccessToken {
        user: &user,
        name: &issue.name,
        token: PersonalAccessToken::hash(&plain),
    })
    .await?;

    Ok(Created(IssuedTokenResource {
        token: plain,
        access_token: TokenResource::from(&token),
    }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    personal_access_token: PersonalAccessToken,
) -> laravel::Result<NoContent> {
    user.authorize(PersonalAccessTokenPolicy::delete, &personal_access_token)
        .await?;

    personal_access_token.delete().await?;

    Ok(NoContent)
}
