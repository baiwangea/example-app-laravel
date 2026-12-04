use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{PersonalAccessToken, Post, User};

#[derive(Serialize)]
pub struct UserResource {
    pub id: i64,
    pub name: String,
    pub email: String,
}

impl From<&User> for UserResource {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct TokenResource {
    pub id: i64,
    pub name: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl From<&PersonalAccessToken> for TokenResource {
    fn from(token: &PersonalAccessToken) -> Self {
        Self {
            id: token.id,
            name: token.name.clone(),
            last_used_at: token.last_used_at,
            expires_at: token.expires_at,
            created_at: token.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct IssuedTokenResource {
    pub token: String,
    pub access_token: TokenResource,
}

#[derive(Serialize)]
pub struct PostResource {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<&Post> for PostResource {
    fn from(post: &Post) -> Self {
        Self {
            id: post.id,
            title: post.title.clone(),
            body: post.body.clone(),
            published: post.is_published(),
            published_at: post.published_at,
            created_at: post.created_at,
            updated_at: post.updated_at,
        }
    }
}
