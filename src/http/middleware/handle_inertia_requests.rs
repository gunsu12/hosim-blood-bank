use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{User, UserRbacSnapshot};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let rbac = match &user {
            Some(current_user) => current_user.rbac_snapshot().await?,
            None => UserRbacSnapshot {
                is_super_admin: false,
                roles: Vec::new(),
                permissions: Vec::new(),
            },
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            "auth.user" => user,
            "auth.roles" => rbac.roles,
            "auth.permissions" => rbac.permissions,
            "auth.is_super_admin" => rbac.is_super_admin,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
