use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{me, posts, published_posts, tokens};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .post("/tokens", tokens::store)
        .middleware(Throttle::per_minute(10).bucket("issue-tokens"));

    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(120).bucket("api"))
        .group(|route| {
            route.get("/me", me::show);

            route.get("/tokens", tokens::index);
            route.delete("/tokens/{personal_access_token}", tokens::destroy);

            resource!(posts::{index, store, show, update, destroy});
            route.post("/posts/{post}/publication", published_posts::store);
            route.delete("/posts/{post}/publication", published_posts::destroy);
        });
}
