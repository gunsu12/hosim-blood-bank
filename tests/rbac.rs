use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{roles, sessions, users};
use app::models::{Location, Permission, Role, RolePolicy, Storage, Supplier, User, UserPolicy};
use laravel::auth::Authorizable;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_roles(role_slugs: &[&str]) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    for slug in role_slugs {
        assign_role_to_user(&user, slug).await?;
    }
    Ok(user)
}

#[laravel::test]
async fn seed_rbac_is_idempotent_and_populates_default_roles_and_permissions(app: Application) -> laravel::Result<()> {
    let first = seed_rbac().await?;
    assert_eq!(first.permissions, 37);
    assert_eq!(first.roles, 4);

    let second = seed_rbac().await?;
    assert_eq!(second, first);

    app.assert_database_count("permissions", 37).await;
    app.assert_database_count("roles", 4).await;

    let super_admin = Role::query()
        .filter(Role::slug.eq(Role::SUPER_ADMIN))
        .first_or_fail()
        .await?;
    assert!(super_admin.is_system);

    Ok(())
}

#[laravel::test]
async fn users_evaluate_roles_permissions_and_multi_role_unions(_app: Application) -> laravel::Result<()> {
    seed_rbac().await?;
    let user = User::factory().create().await?;

    let role_a = create!(Role {
        name: "Penerima Sampel",
        slug: "penerima_sampel",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let role_b = create!(Role {
        name: "Pengelola Cold Chain",
        slug: "cold_chain",
        description: None::<String>,
        is_system: false,
    })
    .await?;

    let perm_supplier_view = Permission::query()
        .filter(Permission::slug.eq("suppliers.view"))
        .first_or_fail()
        .await?;
    let perm_storage_create = Permission::query()
        .filter(Permission::slug.eq("storages.create"))
        .first_or_fail()
        .await?;

    role_a.permissions().attach(&perm_supplier_view).await?;
    role_b.permissions().attach(&perm_storage_create).await?;

    user.roles().sync([role_a.id, role_b.id]).await?;

    assert!(user.has_role("penerima_sampel").await?);
    assert!(user.has_role("cold_chain").await?);
    assert!(!user.is_super_admin().await?);
    assert!(user.has_permission("suppliers.view").await?);
    assert!(user.has_permission("storages.create").await?);
    assert!(!user.has_permission("roles.view").await?);
    assert!(user.has_any_permission(&["roles.view", "storages.create"]).await?);

    let snapshot = user.rbac_snapshot().await?;
    assert!(!snapshot.is_super_admin);
    assert_eq!(snapshot.roles.len(), 2);
    assert_eq!(
        snapshot.permissions,
        vec!["storages.create".to_owned(), "suppliers.view".to_owned()]
    );

    Ok(())
}

#[laravel::test]
async fn rbac_enforces_granular_permissions_across_resources(app: Application) -> laravel::Result<()> {
    let roleless = user_with_roles(&[]).await?;
    let viewer = user_with_roles(&["viewer"]).await?;
    let operator = user_with_roles(&["operator"]).await?;
    let supplier = Supplier::factory().minimal().create().await?;
    let location = Location::factory().minimal().create().await?;
    let storage = Storage::factory().minimal().create().await?;

    for path in [
        "/suppliers",
        "/locations",
        "/storages",
        "/blood-components",
        "/blood-receipts",
        "/blood-units",
        "/settings",
        "/administrative-regions",
        "/roles",
        "/users",
    ] {
        app.get(path).acting_as(&roleless).await.assert_forbidden();
    }

    app.get("/suppliers").acting_as(&viewer).await.assert_ok();
    app.get("/locations").acting_as(&viewer).await.assert_ok();
    app.get("/storages").acting_as(&viewer).await.assert_ok();
    app.get("/blood-components").acting_as(&viewer).await.assert_ok();
    app.get("/blood-receipts").acting_as(&viewer).await.assert_ok();
    app.get("/blood-units").acting_as(&viewer).await.assert_ok();
    app.get("/settings").acting_as(&viewer).await.assert_forbidden();
    app.get("/administrative-regions").acting_as(&viewer).await.assert_ok();

    app.get("/suppliers/create").acting_as(&viewer).await.assert_forbidden();
    app.get("/locations/create").acting_as(&viewer).await.assert_forbidden();
    app.get("/storages/create").acting_as(&viewer).await.assert_forbidden();
    app.get("/blood-components/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.get("/blood-receipts/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.get("/blood-units/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.get("/roles").acting_as(&viewer).await.assert_forbidden();
    app.get("/users").acting_as(&viewer).await.assert_forbidden();
    app.post("/locations")
        .acting_as(&viewer)
        .form([("name", "Blocked")])
        .await
        .assert_forbidden();
    app.delete(format!("/suppliers/{}", supplier.uuid))
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    app.get("/locations/create").acting_as(&operator).await.assert_ok();
    app.post("/locations")
        .acting_as(&operator)
        .form([("name", "Ruang Operator")])
        .await
        .assert_redirect_to("/locations");
    app.delete(format!("/locations/{}", location.id))
        .acting_as(&operator)
        .await
        .assert_forbidden();
    app.delete(format!("/storages/{}", storage.id))
        .acting_as(&operator)
        .await
        .assert_forbidden();
    app.get("/roles").acting_as(&operator).await.assert_forbidden();
    app.get("/users").acting_as(&operator).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn guests_and_role_crud_respect_policies_uniqueness_and_protections(app: Application) -> laravel::Result<()> {
    seed_rbac().await?;
    let login_url = route!(sessions::create)?;
    app.get("/roles").await.assert_redirect_to(&login_url);
    app.get("/users").await.assert_redirect_to(&login_url);

    let super_admin = user_with_roles(&[Role::SUPER_ADMIN]).await?;
    let supplier_view = Permission::query()
        .filter(Permission::slug.eq("suppliers.view"))
        .first_or_fail()
        .await?;
    let locations_view = Permission::query()
        .filter(Permission::slug.eq("locations.view"))
        .first_or_fail()
        .await?;
    let supplier_view_id = supplier_view.id.to_string();
    let locations_view_id = locations_view.id.to_string();

    app.get("/roles")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Index")
        .has_count("roles.data", 4);

    app.get("/roles/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Create")
        .has_count("permissions", 37);

    app.post("/roles")
        .from("/roles/create")
        .acting_as(&super_admin)
        .form([
            ("name", "Auditor Kualitas"),
            ("slug", "auditor_kualitas"),
            ("description", "Memantau data mutu bank darah"),
            ("permission_ids[0]", supplier_view_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(roles::index)?);

    let custom_role = Role::query()
        .filter(Role::slug.eq("auditor_kualitas"))
        .with(Role::permissions)
        .first_or_fail()
        .await?;
    assert_eq!(custom_role.permissions.len(), 1);

    app.post("/roles")
        .from("/roles/create")
        .acting_as(&super_admin)
        .form([("name", "Duplicate"), ("slug", "auditor_kualitas")])
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    app.put(&route!(roles::update, &custom_role)?)
        .from(&route!(roles::edit, &custom_role)?)
        .acting_as(&super_admin)
        .form([
            ("name", "Auditor Mutu"),
            ("slug", "auditor_kualitas"),
            ("description", "Diperbarui"),
            ("permission_ids[0]", supplier_view_id.as_str()),
            ("permission_ids[1]", locations_view_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(roles::show, &custom_role)?);

    let reloaded = Role::query()
        .filter(Role::id.eq(custom_role.id))
        .with(Role::permissions)
        .first_or_fail()
        .await?;
    assert_eq!(reloaded.name, "Auditor Mutu");
    assert_eq!(reloaded.permissions.len(), 2);

    let assigned_user = User::factory().create().await?;
    assigned_user.roles().attach(&reloaded).await?;

    app.delete(&route!(roles::destroy, &reloaded)?)
        .from(&route!(roles::show, &reloaded)?)
        .acting_as(&super_admin)
        .await
        .assert_redirect_to(route!(roles::show, &reloaded)?);
    app.assert_model_exists(&reloaded).await;

    assigned_user.roles().detach(&reloaded).await?;
    app.delete(&route!(roles::destroy, &reloaded)?)
        .acting_as(&super_admin)
        .await
        .assert_redirect_to(route!(roles::index)?);
    app.assert_model_missing(&reloaded).await;

    let system_role = Role::query()
        .filter(Role::slug.eq(Role::SUPER_ADMIN))
        .first_or_fail()
        .await?;
    let role_manager_role = create!(Role {
        name: "Role Manager",
        slug: "role_manager",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let perms = Permission::query()
        .filter(Permission::slug.is_in(["roles.view", "roles.update", "roles.delete"]))
        .get()
        .await?;
    let perm_ids: Vec<_> = perms.iter().map(|perm| perm.id).collect();
    role_manager_role.permissions().sync(&perm_ids).await?;
    let non_super_manager = User::factory().create().await?;
    non_super_manager.roles().attach(&role_manager_role).await?;

    assert!(!non_super_manager.can(RolePolicy::update, &system_role).await?);
    assert!(!non_super_manager.can(RolePolicy::delete, &system_role).await?);
    assert!(!super_admin.can(RolePolicy::delete, &system_role).await?);

    app.get(&route!(roles::edit, &system_role)?)
        .acting_as(&non_super_manager)
        .await
        .assert_forbidden();
    app.delete(&route!(roles::destroy, &system_role)?)
        .acting_as(&super_admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn user_role_assignment_enforces_escalation_and_last_super_admin_guards(app: Application) -> laravel::Result<()> {
    let super_admin = user_with_roles(&[Role::SUPER_ADMIN]).await?;
    let admin = user_with_roles(&["admin"]).await?;
    let regular_user = User::factory().create().await?;

    let super_admin_role = Role::query()
        .filter(Role::slug.eq(Role::SUPER_ADMIN))
        .first_or_fail()
        .await?;
    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;
    let viewer_role = Role::query().filter(Role::slug.eq("viewer")).first_or_fail().await?;

    let super_admin_role_id = super_admin_role.id.to_string();
    let operator_role_id = operator_role.id.to_string();
    let viewer_role_id = viewer_role.id.to_string();

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 3);

    assert!(!admin.can(UserPolicy::assign_roles, &super_admin).await?);
    app.get(&route!(users::edit, &super_admin)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &regular_user)?)
        .acting_as(&admin)
        .form([("role_ids[0]", super_admin_role_id.as_str())])
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &regular_user)?)
        .acting_as(&admin)
        .form([
            ("role_ids[0]", operator_role_id.as_str()),
            ("role_ids[1]", viewer_role_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(users::show, &regular_user)?);

    let assigned_count = Role::query()
        .has_where(Role::users, User::id.eq(regular_user.id))
        .count()
        .await?;
    assert_eq!(assigned_count, 2);

    app.put(&route!(users::update, &super_admin)?)
        .from(&route!(users::edit, &super_admin)?)
        .acting_as(&super_admin)
        .form([("role_ids[0]", viewer_role_id.as_str())])
        .await
        .assert_redirect_back_with_errors(&["role_ids"]);
    assert!(super_admin.is_super_admin().await?);

    let second_super_admin = user_with_roles(&[Role::SUPER_ADMIN]).await?;
    assert!(second_super_admin.is_super_admin().await?);

    app.put(&route!(users::update, &super_admin)?)
        .from(&route!(users::edit, &super_admin)?)
        .acting_as(&super_admin)
        .form([("role_ids[0]", viewer_role_id.as_str())])
        .await
        .assert_redirect_to(route!(users::show, &super_admin)?);
    assert!(!super_admin.is_super_admin().await?);

    Ok(())
}

#[laravel::test]
async fn inertia_shares_rbac_roles_and_permissions(app: Application) -> laravel::Result<()> {
    let operator = user_with_roles(&["operator"]).await?;

    app.get("/dashboard")
        .acting_as(&operator)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.is_super_admin", false)
        .has_count("auth.roles", 1)
        .equals("auth.roles.0", "operator")
        .has_count("auth.permissions", 20);

    Ok(())
}

#[laravel::test]
async fn non_super_admin_cannot_escalate_permissions_via_roles_and_users_list_is_scoped(
    app: Application,
) -> laravel::Result<()> {
    seed_rbac().await?;

    let limited_manager_role = create!(Role {
        name: "Limited Role Manager",
        slug: "limited_role_manager",
        description: None::<String>,
        is_system: false,
    })
    .await?;

    let allowed_perms = Permission::query()
        .filter(Permission::slug.is_in(["roles.view", "roles.create", "roles.update", "suppliers.view"]))
        .get()
        .await?;
    let allowed_ids: Vec<_> = allowed_perms.iter().map(|perm| perm.id).collect();
    limited_manager_role.permissions().sync(&allowed_ids).await?;

    let manager = User::factory().create().await?;
    manager.roles().attach(&limited_manager_role).await?;

    let supplier_view_id = allowed_perms
        .iter()
        .find(|perm| perm.slug == "suppliers.view")
        .expect("suppliers.view permission")
        .id
        .to_string();
    let assign_roles_perm = Permission::query()
        .filter(Permission::slug.eq("users.assign_roles"))
        .first_or_fail()
        .await?;
    let assign_roles_perm_id = assign_roles_perm.id.to_string();

    app.get(&route!(roles::show, &limited_manager_role)?)
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Show")
        .missing("role.users");

    app.post("/roles")
        .acting_as(&manager)
        .form([
            ("name", "Escalated Role"),
            ("slug", "escalated_role"),
            ("permission_ids[0]", assign_roles_perm_id.as_str()),
        ])
        .await
        .assert_forbidden();

    app.post("/roles")
        .acting_as(&manager)
        .form([
            ("name", "Allowed Custom Role"),
            ("slug", "allowed_custom_role"),
            ("permission_ids[0]", supplier_view_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(roles::index)?);

    let created_custom = Role::query()
        .filter(Role::slug.eq("allowed_custom_role"))
        .first_or_fail()
        .await?;

    app.put(&route!(roles::update, &created_custom)?)
        .acting_as(&manager)
        .form([
            ("name", "Allowed Custom Role"),
            ("slug", "allowed_custom_role"),
            ("permission_ids[0]", supplier_view_id.as_str()),
            ("permission_ids[1]", assign_roles_perm_id.as_str()),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn non_super_admin_cannot_modify_or_delete_higher_privileged_roles(app: Application) -> laravel::Result<()> {
    seed_rbac().await?;

    let role_manager_role = create!(Role {
        name: "Role Governance",
        slug: "role_governance",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let role_perms = Permission::query()
        .filter(Permission::slug.is_in(["roles.view", "roles.update", "roles.delete"]))
        .get()
        .await?;
    let role_perm_ids: Vec<_> = role_perms.iter().map(|perm| perm.id).collect();
    role_manager_role.permissions().sync(&role_perm_ids).await?;

    let actor = User::factory().create().await?;
    actor.roles().attach(&role_manager_role).await?;

    let admin_role = Role::query().filter(Role::slug.eq("admin")).first_or_fail().await?;
    let unused_higher_role = create!(Role {
        name: "User Deleter Role",
        slug: "user_deleter_higher",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let users_delete_perm = Permission::query()
        .filter(Permission::slug.eq("users.delete"))
        .first_or_fail()
        .await?;
    unused_higher_role.permissions().attach(&users_delete_perm).await?;

    assert!(!actor.can(RolePolicy::update, &admin_role).await?);
    assert!(!actor.can(RolePolicy::delete, &unused_higher_role).await?);

    app.get(&route!(roles::edit, &admin_role)?)
        .acting_as(&actor)
        .await
        .assert_forbidden();

    app.put(&route!(roles::update, &admin_role)?)
        .acting_as(&actor)
        .form([("name", "Stripped Admin"), ("slug", "admin")])
        .await
        .assert_forbidden();

    app.delete(&route!(roles::destroy, &unused_higher_role)?)
        .acting_as(&actor)
        .await
        .assert_forbidden();
    app.assert_model_exists(&unused_higher_role).await;

    Ok(())
}
