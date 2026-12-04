use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{PersonalAccessToken, User};

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(plain) = request.bearer_token() else {
            return Ok(None);
        };

        let hash = PersonalAccessToken::hash(plain);

        let Some(mut token) =
            PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash)).await?
        else {
            return Ok(None);
        };

        if token.is_expired() {
            return Ok(None);
        }

        let Some(user) = User::find(token.user_id).await? else {
            return Ok(None);
        };

        token.touch_last_used().await?;

        Ok(Some(user))
    }
}
