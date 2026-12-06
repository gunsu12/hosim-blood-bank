use std::collections::{BTreeSet, HashSet};

use laravel::auth::{Authenticated, RememberToken};
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest, invalid};
use serde::Serialize;

use crate::models::{Permission, Role, User, UserPolicy};

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub role_id: Option<Uuid>,
}

#[laravel::input(fills = User)]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(50), distinct, each(exists(Role::id)))]
    pub role_ids: Vec<Uuid>,
}

impl ValidatesRequest for StoreUserInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authorize(UserPolicy::create, ()).await?;

        Ok(true)
    }
}

#[laravel::input(fills = User)]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
    #[fill(skip)]
    #[validate(password, confirmed)]
    pub password: Option<Password>,
    #[fill(skip)]
    #[validate(max_items(50), distinct, each(exists(Role::id)))]
    pub role_ids: Sometimes<Vec<Uuid>>,
}

impl ValidatesRequest for UpdateUserInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let target: User = request.model("user").await?;
        let allowed =
            request.can(UserPolicy::update, &target).await? || request.can(UserPolicy::assign_roles, &target).await?;

        Ok(allowed)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let target: User = request.model("user").await?;

        Ok(rules.field("email", [Rule::unique(User::email).ignore(target.id)]))
    }
}

#[derive(Serialize)]
struct RoleOption {
    id: Uuid,
    name: String,
    slug: String,
    is_system: bool,
}

async fn selectable_roles(actor: &User) -> laravel::Result<Vec<Role>> {
    let all_roles = Role::query()
        .with_count(Role::permissions)
        .order_by(Role::is_system.desc())
        .order_by(Role::name)
        .get()
        .await?;

    if actor.is_super_admin().await? {
        return Ok(all_roles);
    }

    let actor_permissions: HashSet<String> = actor.rbac_snapshot().await?.permissions.into_iter().collect();
    let roles_with_perms = Role::query().with(Role::permissions).get().await?;
    let allowed_ids: HashSet<Uuid> = roles_with_perms
        .into_iter()
        .filter(|role| {
            role.is_system
                || role
                    .permissions
                    .iter()
                    .all(|perm| actor_permissions.contains(&perm.slug))
        })
        .map(|role| role.id)
        .collect();

    Ok(all_roles
        .into_iter()
        .filter(|role| allowed_ids.contains(&role.id))
        .collect())
}

async fn ensure_can_assign_roles(actor: &User, role_ids: &[Uuid]) -> laravel::Result<()> {
    if role_ids.is_empty() || actor.is_super_admin().await? {
        return Ok(());
    }

    let requested_roles = Role::query()
        .filter(Role::id.is_in(role_ids))
        .with(Role::permissions)
        .get()
        .await?;

    if requested_roles
        .iter()
        .any(|role| role.is_system || role.slug == Role::SUPER_ADMIN)
    {
        laravel::abort!(
            403,
            "Hanya Super Admin yang dapat menetapkan atau mengubah role Super Admin."
        );
    }

    let actor_permissions: HashSet<String> = actor.rbac_snapshot().await?.permissions.into_iter().collect();

    if requested_roles.iter().any(|role| {
        role.permissions
            .iter()
            .any(|permission| !actor_permissions.contains(&permission.slug))
    }) {
        laravel::abort!(
            403,
            "Anda tidak dapat menetapkan role yang memiliki izin di luar hak akses Anda."
        );
    }

    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .with(User::roles.query(|query| query.order_by(Role::is_system.desc()).order_by(Role::name)))
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| User::name.contains(search) | User::email.contains(search)),
        )
        .filter(
            filters
                .role_id
                .map(|role_id| User::roles.exists_where(Role::id.eq(role_id))),
        )
        .order_by(User::name)
        .order_by(User::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    let roles: Vec<RoleOption> = Role::query()
        .order_by(Role::is_system.desc())
        .order_by(Role::name)
        .get()
        .await?
        .into_iter()
        .map(|role| RoleOption {
            id: role.id,
            name: role.name,
            slug: role.slug,
            is_system: role.is_system,
        })
        .collect();

    Ok(inertia::render("users/Index", props! { users, filters, roles }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::create, ()).await?;

    let roles = if actor.has_permission("users.assign_roles").await? {
        selectable_roles(&actor).await?
    } else {
        Vec::new()
    };

    Ok(inertia::render("users/Create", props! { roles }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<StoreUserInput>,
) -> laravel::Result<Redirect> {
    if !input.role_ids.is_empty() && !actor.has_permission("users.assign_roles").await? {
        laravel::abort!(403, "Anda tidak memiliki izin untuk menetapkan role pengguna.");
    }

    let created_user = db::transaction(async |_| {
        ensure_can_assign_roles(&actor, &input.role_ids).await?;

        let created = create!(User { ..&input }).await?;

        if !input.role_ids.is_empty() {
            created.roles().sync(&input.role_ids).await?;
        }

        Ok::<User, laravel::Error>(created)
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Pengguna \"{}\" berhasil ditambahkan.", created_user.name),
    )?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view, &user).await?;

    user.load(User::roles.query(|query| {
        query
            .with(Role::permissions.query(|q| q.order_by(Permission::module).order_by(Permission::name)))
            .order_by(Role::is_system.desc())
            .order_by(Role::name)
    }))
    .await?;

    let is_super_admin = user.roles.iter().any(|role| role.slug == Role::SUPER_ADMIN);
    let mut permission_slugs = BTreeSet::new();
    for role in &user.roles {
        for permission in &role.permissions {
            permission_slugs.insert(permission.slug.clone());
        }
    }

    if is_super_admin {
        for permission in Permission::query().order_by(Permission::slug).get().await? {
            permission_slugs.insert(permission.slug);
        }
    }

    let effective_permissions: Vec<String> = permission_slugs.into_iter().collect();

    Ok(inertia::render(
        "users/Show",
        props! {
            target_user => user,
            effective_permissions,
        },
    ))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    if !actor.can(UserPolicy::update, &user).await? && !actor.can(UserPolicy::assign_roles, &user).await? {
        laravel::abort!(403, "This action is unauthorized.");
    }

    user.load(User::roles.query(|query| query.order_by(Role::is_system.desc()).order_by(Role::name)))
        .await?;

    let roles = if actor.can(UserPolicy::assign_roles, &user).await? {
        selectable_roles(&actor).await?
    } else {
        Vec::new()
    };

    Ok(inertia::render("users/Edit", props! { target_user => user, roles }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    let wants_profile = !input.name.is_missing() || !input.email.is_missing() || input.password.is_some();

    if wants_profile && !actor.can(UserPolicy::update, &user).await? {
        laravel::abort!(403, "Anda tidak memiliki izin untuk mengubah profil pengguna.");
    }

    if input.role_ids.present().is_some() && !actor.can(UserPolicy::assign_roles, &user).await? {
        laravel::abort!(403, "Anda tidak memiliki izin untuk mengatur role pengguna.");
    }

    let updated_name = db::transaction(async |_| {
        if input.role_ids.present().is_some() {
            db::table("roles")
                .filter(col("slug").eq(Role::SUPER_ADMIN))
                .lock_for_update()
                .value::<Uuid>("id")
                .await?;
        }

        db::table("users")
            .filter(col("id").eq(user.id as i64))
            .lock_for_update()
            .value::<i64>("id")
            .await?
            .or_abort(404)?;

        let mut locked_user = User::find_or_fail(user.id).await?;
        if !actor.can_manage_user(&locked_user).await? {
            laravel::abort!(403, "Anda tidak memiliki izin untuk mengubah pengguna ini.");
        }

        let mut roles_changed = false;
        let email_changed = input.email.present().is_some_and(|email| email != &locked_user.email);

        if let Some(role_ids) = input.role_ids.present() {
            let actor_is_super_admin = actor.is_super_admin().await?;
            let target_is_super_admin = locked_user.is_super_admin().await?;

            if !actor_is_super_admin && target_is_super_admin {
                laravel::abort!(
                    403,
                    "Hanya Super Admin yang dapat menetapkan atau mengubah role Super Admin."
                );
            }

            ensure_can_assign_roles(&actor, role_ids).await?;

            if let Some(sa_role) = Role::query().filter(Role::slug.eq(Role::SUPER_ADMIN)).first().await? {
                let assigns_super_admin = role_ids.contains(&sa_role.id);

                if target_is_super_admin && !assigns_super_admin {
                    let super_admin_count: u64 = sa_role.users().count().await?;
                    if super_admin_count <= 1 {
                        invalid!(
                            role_ids => "Tidak dapat mencabut role Super Admin dari satu-satunya Super Admin yang tersisa."
                        );
                    }
                }
            }

            let existing_ids: BTreeSet<Uuid> = Role::query()
                .has_where(Role::users, User::id.eq(locked_user.id))
                .get()
                .await?
                .into_iter()
                .map(|role| role.id)
                .collect();
            let requested_ids: BTreeSet<Uuid> = role_ids.iter().copied().collect();
            roles_changed = existing_ids != requested_ids;

            locked_user.roles().sync(role_ids).await?;
        }

        let clear_remember_token = input.password.is_some() || (actor.id != locked_user.id && roles_changed);

        if wants_profile || clear_remember_token {
            let mut updater = locked_user.update().fill(&input);
            if let Some(password) = input.password.as_ref() {
                updater = updater.password(password);
            }
            if email_changed {
                updater = updater.email_verified_at(None::<Timestamp>);
            }
            if clear_remember_token {
                updater = updater.remember_token(None::<RememberToken>);
            }
            updater.await?;
        }

        if actor.id != locked_user.id && (input.password.is_some() || roles_changed) {
            db::table("sessions")
                .filter(col("user_id").eq(locked_user.id as i64))
                .delete()
                .await?;
        }

        Ok::<String, laravel::Error>(locked_user.name)
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Data pengguna \"{updated_name}\" berhasil diperbarui."),
    )?;

    Ok(redirect!(show, &user))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

    let name = user.name.clone();

    let blocked = db::transaction(async |_| {
        db::table("roles")
            .filter(col("slug").eq(Role::SUPER_ADMIN))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?;

        db::table("users")
            .filter(col("id").eq(user.id as i64))
            .lock_for_update()
            .value::<i64>("id")
            .await?
            .or_abort(404)?;

        let locked_user = User::find_or_fail(user.id).await?;
        if !actor.can_manage_user(&locked_user).await? {
            laravel::abort!(403, "Anda tidak memiliki izin untuk menghapus pengguna ini.");
        }

        if locked_user.is_super_admin().await?
            && let Some(sa_role) = Role::query().filter(Role::slug.eq(Role::SUPER_ADMIN)).first().await?
        {
            let super_admin_count: u64 = sa_role.users().count().await?;
            if super_admin_count <= 1 {
                return Ok::<bool, laravel::Error>(true);
            }
        }

        db::table("sessions")
            .filter(col("user_id").eq(locked_user.id as i64))
            .delete()
            .await?;

        locked_user.delete().await?;
        Ok(false)
    })
    .await?;

    if blocked {
        inertia::flash("error", "Tidak dapat menghapus satu-satunya Super Admin yang tersisa.")?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", format!("Pengguna \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
