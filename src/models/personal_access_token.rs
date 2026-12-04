use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

#[model]
pub struct PersonalAccessToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PersonalAccessToken {
    pub fn hash(plain: &str) -> String {
        hex::encode(Sha256::digest(plain.as_bytes()))
    }

    pub fn generate_plain() -> String {
        format!("pat_{}", str::random(40))
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at < laravel::now().into())
    }

    pub async fn touch_last_used(&mut self) -> laravel::Result<()> {
        update!(self { last_used_at: laravel::now() }).quietly().await?;
        Ok(())
    }
}

pub struct PersonalAccessTokenPolicy;

#[policy]
impl PersonalAccessTokenPolicy {
    pub fn view(user: &User, token: &PersonalAccessToken) -> Access {
        if user.id == token.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn delete(user: &User, token: &PersonalAccessToken) -> Access {
        if user.id == token.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(PersonalAccessToken)]
pub struct PersonalAccessTokenFactory;

impl PersonalAccessTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PersonalAccessToken> {
        create!(PersonalAccessToken {
            user: User::factory(),
            name: fake.words(2),
            token: PersonalAccessToken::hash(&PersonalAccessToken::generate_plain()),
        })
    }
}
