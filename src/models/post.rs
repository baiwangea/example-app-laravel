use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Post {
    pub fn is_published(&self) -> bool {
        self.published_at.is_some()
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view(user: &User, post: &Post) -> Access {
        ownership(user, post)
    }

    pub fn update(user: &User, post: &Post) -> Access {
        ownership(user, post)
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        ownership(user, post)
    }

    pub fn create(_user: &User) -> bool {
        true
    }
}

fn ownership(user: &User, post: &Post) -> Access {
    if user.id == post.user_id {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now()))
    }
}
