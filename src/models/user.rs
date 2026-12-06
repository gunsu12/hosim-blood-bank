use std::collections::{BTreeSet, HashSet};

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, Relation, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Permission, Role};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

#[derive(Clone, Debug, Serialize)]
pub struct UserRbacSnapshot {
    pub is_super_admin: bool,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl User {
    pub async fn has_role(&self, slug: &str) -> laravel::Result<bool> {
        Role::query()
            .filter(Role::slug.eq(slug))
            .has_where(Role::users, User::id.eq(self.id))
            .exists()
            .await
    }

    pub async fn is_super_admin(&self) -> laravel::Result<bool> {
        self.has_role(Role::SUPER_ADMIN).await
    }

    pub async fn has_permission(&self, slug: &str) -> laravel::Result<bool> {
        Role::query()
            .has_where(Role::users, User::id.eq(self.id))
            .filter(Role::slug.eq(Role::SUPER_ADMIN) | Role::permissions.exists_where(Permission::slug.eq(slug)))
            .exists()
            .await
    }

    pub async fn has_any_permission(&self, slugs: &[&str]) -> laravel::Result<bool> {
        if slugs.is_empty() {
            return self.is_super_admin().await;
        }

        let owned_slugs: Vec<String> = slugs.iter().map(|slug| (*slug).to_owned()).collect();

        Role::query()
            .has_where(Role::users, User::id.eq(self.id))
            .filter(
                Role::slug.eq(Role::SUPER_ADMIN) | Role::permissions.exists_where(Permission::slug.is_in(&owned_slugs)),
            )
            .exists()
            .await
    }

    pub async fn rbac_snapshot(&self) -> laravel::Result<UserRbacSnapshot> {
        let assigned_roles = Role::query()
            .has_where(Role::users, User::id.eq(self.id))
            .with(Role::permissions)
            .order_by(Role::name)
            .get()
            .await?;
        let mut is_super_admin = false;
        let mut role_slugs = Vec::with_capacity(assigned_roles.len());
        let mut permission_slugs = BTreeSet::new();

        for role in &assigned_roles {
            if role.slug == Role::SUPER_ADMIN {
                is_super_admin = true;
            }
            role_slugs.push(role.slug.clone());

            for permission in &role.permissions {
                permission_slugs.insert(permission.slug.clone());
            }
        }

        if is_super_admin {
            for permission in Permission::query().order_by(Permission::slug).get().await? {
                permission_slugs.insert(permission.slug);
            }
        }

        Ok(UserRbacSnapshot {
            is_super_admin,
            roles: role_slugs,
            permissions: permission_slugs.into_iter().collect(),
        })
    }

    pub async fn can_manage_role(&self, role: &Role) -> laravel::Result<bool> {
        if self.is_super_admin().await? {
            return Ok(true);
        }

        if role.is_system || role.slug == Role::SUPER_ADMIN {
            return Ok(false);
        }

        let role_permissions = Permission::query()
            .has_where(Permission::roles, Role::id.eq(role.id))
            .get()
            .await?;

        if role_permissions.is_empty() {
            return Ok(true);
        }

        let actor_permissions: HashSet<String> = self.rbac_snapshot().await?.permissions.into_iter().collect();

        Ok(role_permissions
            .iter()
            .all(|permission| actor_permissions.contains(&permission.slug)))
    }

    pub async fn can_manage_user(&self, target: &User) -> laravel::Result<bool> {
        if self.is_super_admin().await? || self.id == target.id {
            return Ok(true);
        }

        if target.is_super_admin().await? {
            return Ok(false);
        }

        let target_snapshot = target.rbac_snapshot().await?;
        if target_snapshot.permissions.is_empty() {
            return Ok(true);
        }

        let actor_permissions: HashSet<String> = self.rbac_snapshot().await?.permissions.into_iter().collect();

        Ok(target_snapshot
            .permissions
            .iter()
            .all(|slug| actor_permissions.contains(slug)))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("users.view").await
    }

    pub async fn view(user: &User, _target: &User) -> laravel::Result<bool> {
        user.has_permission("users.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("users.create").await
    }

    pub async fn update(user: &User, target: &User) -> laravel::Result<bool> {
        if !user.has_permission("users.update").await? {
            return Ok(false);
        }

        user.can_manage_user(target).await
    }

    pub async fn delete(user: &User, target: &User) -> laravel::Result<bool> {
        if user.id == target.id {
            return Ok(false);
        }

        if !user.has_permission("users.delete").await? {
            return Ok(false);
        }

        user.can_manage_user(target).await
    }

    pub async fn assign_roles(user: &User, target: &User) -> laravel::Result<bool> {
        if !user.has_permission("users.assign_roles").await? {
            return Ok(false);
        }

        user.can_manage_user(target).await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
