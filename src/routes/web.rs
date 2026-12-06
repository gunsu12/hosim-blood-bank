use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    administrative_regions, dashboard, locations, registered_users, roles, sessions, storages, suppliers, users,
    welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registered_users::create);
        route.post("/register", registered_users::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);
        route.get("/administrative-regions", administrative_regions::index);
        resource!(suppliers);
        resource!(locations);
        resource!(storages);
        resource!(roles);
        resource!(users);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
