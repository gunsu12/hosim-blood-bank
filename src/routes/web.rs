use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    administrative_regions, blood_components, blood_receipt_verifications, blood_receipts, blood_unit_moves,
    blood_unit_statuses, blood_units, dashboard, locations, registered_users, roles, sessions, storages, suppliers,
    system_settings, users, welcome,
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
        resource!(blood_components);
        resource!(blood_receipts);
        route.post(
            "/blood-receipts/{blood_receipt}/verifications",
            blood_receipt_verifications::store,
        );
        resource!(blood_units);
        route.post("/blood-units/{blood_unit}/moves", blood_unit_moves::store);
        route.post("/blood-units/{blood_unit}/statuses", blood_unit_statuses::store);
        route.get("/settings", system_settings::edit);
        route.put("/settings", system_settings::update);
        resource!(roles);
        resource!(users);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
