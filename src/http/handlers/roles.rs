use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde::Serialize;

use crate::models::{Permission, Role, RolePolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct RoleFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Role)]
pub struct RoleInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100), regex(r"\A[a-z0-9_]+\z"))]
    pub slug: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(100), distinct, each(exists(Permission::id)))]
    pub permission_ids: Vec<Uuid>,
}

impl ValidatesRequest for RoleInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("role").is_some() {
            let role: Role = request.model("role").await?;
            request.authorize(RolePolicy::update, &role).await?;
        } else {
            request.authorize(RolePolicy::create, ()).await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if request.route("role").is_some() {
            let role: Role = request.model("role").await?;
            return Ok(rules.field("slug", [Rule::unique(Role::slug).ignore(role.id)]));
        }

        Ok(rules.field("slug", [Rule::unique(Role::slug)]))
    }
}

async fn all_permissions() -> laravel::Result<Vec<Permission>> {
    Permission::query()
        .order_by(Permission::module)
        .order_by(Permission::name)
        .get()
        .await
}

async fn available_permissions(actor: &User) -> laravel::Result<Vec<Permission>> {
    let permissions = all_permissions().await?;
    if actor.is_super_admin().await? {
        return Ok(permissions);
    }

    let actor_permissions: HashSet<String> = actor.rbac_snapshot().await?.permissions.into_iter().collect();

    Ok(permissions
        .into_iter()
        .filter(|permission| actor_permissions.contains(&permission.slug))
        .collect())
}

async fn ensure_can_grant_permissions(actor: &User, permission_ids: &[Uuid]) -> laravel::Result<()> {
    if permission_ids.is_empty() || actor.is_super_admin().await? {
        return Ok(());
    }

    let actor_permissions: HashSet<String> = actor.rbac_snapshot().await?.permissions.into_iter().collect();
    let requested = Permission::query()
        .filter(Permission::id.is_in(permission_ids))
        .get()
        .await?;

    if requested
        .iter()
        .any(|permission| !actor_permissions.contains(&permission.slug))
    {
        laravel::abort!(403, "Anda tidak dapat memberikan izin yang tidak Anda miliki.");
    }

    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RoleFilters>,
) -> laravel::Result<Page> {
    user.authorize(RolePolicy::view_any, ()).await?;

    let roles = Role::query()
        .with_count((Role::permissions, Role::users))
        .filter(filters.search.as_deref().map(|search| {
            Role::name.contains(search) | Role::slug.contains(search) | Role::description.contains(search)
        }))
        .order_by(Role::is_system.desc())
        .order_by(Role::name)
        .order_by(Role::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("roles/Index", props! { roles, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(RolePolicy::create, ()).await?;

    let permissions = available_permissions(&user).await?;

    Ok(inertia::render("roles/Create", props! { permissions }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RoleInput>,
) -> laravel::Result<Redirect> {
    if input.slug == Role::SUPER_ADMIN {
        invalid!(slug => "Slug super_admin dicadangkan untuk role sistem.");
    }

    let role = db::transaction(async |_| {
        ensure_can_grant_permissions(&actor, &input.permission_ids).await?;

        let role = create!(Role { ..&input }).await?;
        role.permissions().sync(&input.permission_ids).await?;
        Ok::<Role, laravel::Error>(role)
    })
    .await?;

    inertia::flash("toast", format!("Role \"{}\" berhasil ditambahkan.", role.name))?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut role: Role) -> laravel::Result<Page> {
    user.authorize(RolePolicy::view, &role).await?;

    if user.has_permission("users.view").await? {
        role.load((
            Role::permissions.query(|query| query.order_by(Permission::module).order_by(Permission::name)),
            Role::users.query(|query| query.order_by(User::name).order_by(User::id)),
        ))
        .await?;
    } else {
        role.load(Role::permissions.query(|query| query.order_by(Permission::module).order_by(Permission::name)))
            .await?;
    }

    Ok(inertia::render("roles/Show", props! { role }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut role: Role) -> laravel::Result<Page> {
    user.authorize(RolePolicy::update, &role).await?;

    role.load(Role::permissions.query(|query| query.order_by(Permission::module).order_by(Permission::name)))
        .await?;
    let permissions = available_permissions(&user).await?;

    Ok(inertia::render("roles/Edit", props! { role, permissions }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    role: Role,
    Valid(input): Valid<RoleInput>,
) -> laravel::Result<Redirect> {
    let updated_name = db::transaction(async |_| {
        db::table("roles")
            .filter(col("id").eq(role.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut locked_role = Role::find_or_fail(role.id).await?;

        if locked_role.is_system && input.slug != locked_role.slug {
            invalid!(slug => "Slug role sistem tidak dapat diubah.");
        }

        if !locked_role.is_system && input.slug == Role::SUPER_ADMIN {
            invalid!(slug => "Slug super_admin dicadangkan untuk role sistem.");
        }

        if !actor.can_manage_role(&locked_role).await? {
            laravel::abort!(403, "Anda tidak memiliki izin untuk mengubah role ini.");
        }

        ensure_can_grant_permissions(&actor, &input.permission_ids).await?;

        update!(locked_role { ..&input }).await?;
        locked_role.permissions().sync(&input.permission_ids).await?;
        Ok::<String, laravel::Error>(locked_role.name)
    })
    .await?;

    inertia::flash("toast", format!("Role \"{updated_name}\" berhasil diperbarui."))?;

    Ok(redirect!(show, &role))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    user.authorize(RolePolicy::delete, &role).await?;

    let name = role.name.clone();

    let blocked_users = db::transaction(async |_| {
        let Some(_) = db::table("roles")
            .filter(col("id").eq(role.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
        else {
            return Ok::<Option<u64>, laravel::Error>(None);
        };

        let locked_role = Role::find_or_fail(role.id).await?;
        if locked_role.is_system || !user.can_manage_role(&locked_role).await? {
            laravel::abort!(403, "Anda tidak memiliki izin untuk menghapus role ini.");
        }

        let count: u64 = locked_role.users().count().await?;
        if count > 0 {
            return Ok(Some(count));
        }

        locked_role.delete().await?;
        Ok(None)
    })
    .await?;

    if let Some(count) = blocked_users {
        inertia::flash(
            "error",
            format!("Role \"{name}\" tidak dapat dihapus karena masih digunakan oleh {count} pengguna."),
        )?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", format!("Role \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
