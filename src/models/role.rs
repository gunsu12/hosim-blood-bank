use laravel::auth::policy;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Permission, User};

#[model]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Role {
    pub const SUPER_ADMIN: &'static str = "super_admin";
}

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("roles.view").await
    }

    pub async fn view(user: &User, _role: &Role) -> laravel::Result<bool> {
        user.has_permission("roles.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("roles.create").await
    }

    pub async fn update(user: &User, role: &Role) -> laravel::Result<bool> {
        if role.is_system {
            return user.is_super_admin().await;
        }

        if !user.has_permission("roles.update").await? {
            return Ok(false);
        }

        user.can_manage_role(role).await
    }

    pub async fn delete(user: &User, role: &Role) -> laravel::Result<bool> {
        if role.is_system {
            return Ok(false);
        }

        if !user.has_permission("roles.delete").await? {
            return Ok(false);
        }

        user.can_manage_role(role).await
    }
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        let idx = fake.unique().number(1..=99999);

        create!(Role {
            name: format!("Role {idx}"),
            slug: format!("role_{idx}"),
            description: Some(fake.sentence()),
        })
    }

    pub fn system(self) -> Self {
        self.state(|role, _| role.is_system(true))
    }
}
