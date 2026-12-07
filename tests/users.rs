use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{dashboard, sessions, users};
use app::models::{Permission, Role, User, UserPolicy};
use laravel::auth::{Authorizable, RememberToken};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn user_with_role(slug: &str) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, slug).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_user_routes(app: Application) -> laravel::Result<()> {
    let target = User::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/users").await.assert_redirect_to(&login_url);
    app.get("/users/create").await.assert_redirect_to(&login_url);
    app.post("/users")
        .form([
            ("name", "Petugas Baru"),
            ("email", "petugas@bdrs.local"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(users::show, &target)?)
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(users::edit, &target)?)
        .await
        .assert_redirect_to(&login_url);
    app.put(&route!(users::update, &target)?)
        .form([("name", "Nama Baru"), ("email", "baru@bdrs.local")])
        .await
        .assert_redirect_to(&login_url);
    app.delete(&route!(users::destroy, &target)?)
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn users_can_list_search_and_filter_users_by_role(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let operator = create!(User::factory() {
        name: "Budi Santoso",
        email: "budi.santoso@bdrs.local",
    })
    .await?;
    assign_role_to_user(&operator, "operator").await?;

    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 2);

    app.get("/users?search=budi.santoso")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 1)
        .equals("users.data.0.id", operator.id);

    app.get(format!("/users?role_id={}", operator_role.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 1)
        .equals("users.data.0.id", operator.id);

    Ok(())
}

#[laravel::test]
async fn users_can_create_and_store_a_user_with_roles_and_validation(app: Application) -> laravel::Result<()> {
    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;
    let admin = user_with_role("admin").await?;
    let super_admin_role = Role::query()
        .filter(Role::slug.eq(Role::SUPER_ADMIN))
        .first_or_fail()
        .await?;
    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;

    let super_admin_role_id = super_admin_role.id.to_string();
    let operator_role_id = operator_role.id.to_string();

    app.get("/users/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Create")
        .has_count("roles", 4);

    app.post("/users")
        .from("/users/create")
        .acting_as(&admin)
        .form([
            ("name", ""),
            ("email", admin.email.as_str()),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Escalation Blocked"),
            ("email", "blocked@bdrs.local"),
            ("password", "secret12345"),
            ("password_confirmation", "secret12345"),
            ("role_ids[0]", super_admin_role_id.as_str()),
        ])
        .await
        .assert_forbidden();

    app.post("/users")
        .acting_as(&super_admin)
        .form([
            ("name", "Siti Petugas"),
            ("email", "Siti.Petugas@BDRS.local"),
            ("password", "password12345"),
            ("password_confirmation", "password12345"),
            ("role_ids[0]", operator_role_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    let created = User::query()
        .filter(User::email.eq("siti.petugas@bdrs.local"))
        .first_or_fail()
        .await?;
    assert_eq!(created.name, "Siti Petugas");
    assert!(created.has_role("operator").await?);

    app.post("/login")
        .form([("email", "siti.petugas@bdrs.local"), ("password", "password12345")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&created);

    Ok(())
}

#[laravel::test]
async fn users_can_view_detail_and_update_profile_and_password(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let target = create!(User::factory() {
        name: "Andi Awal",
        email: "andi@bdrs.local",
        password: "initial-password",
    })
    .await?;
    assign_role_to_user(&target, "viewer").await?;

    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;
    let operator_role_id = operator_role.id.to_string();

    app.get(&route!(users::show, &target)?)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Show")
        .equals("target_user.id", target.id)
        .has_count("target_user.roles", 1)
        .has_count("effective_permissions", 6);

    app.put(&route!(users::update, &target)?)
        .from(&route!(users::edit, &target)?)
        .acting_as(&admin)
        .form([
            ("name", "Andi Diperbarui"),
            ("email", "andi@bdrs.local"),
            ("role_ids[0]", operator_role_id.as_str()),
        ])
        .await
        .assert_redirect_to(route!(users::show, &target)?);

    let updated = User::find_or_fail(target.id).await?;
    assert_eq!(updated.name, "Andi Diperbarui");
    assert!(updated.has_role("operator").await?);
    assert!(!updated.has_role("viewer").await?);

    app.post("/login")
        .form([("email", "andi@bdrs.local"), ("password", "initial-password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&updated);

    app.put(&route!(users::update, &target)?)
        .from(&route!(users::edit, &target)?)
        .acting_as(&admin)
        .form([
            ("name", "Andi Password Baru"),
            ("email", "andi.baru@bdrs.local"),
            ("password", "updated-password-123"),
            ("password_confirmation", "updated-password-123"),
        ])
        .await
        .assert_redirect_to(route!(users::show, &target)?);

    app.post("/login")
        .form([("email", "andi.baru@bdrs.local"), ("password", "updated-password-123")])
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn deleting_users_enforces_self_super_admin_and_last_super_admin_guards(app: Application) -> laravel::Result<()> {
    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;
    let admin = user_with_role("admin").await?;
    let regular = User::factory().create().await?;

    app.delete(&route!(users::destroy, &super_admin)?)
        .acting_as(&super_admin)
        .await
        .assert_forbidden();
    app.assert_model_exists(&super_admin).await;

    app.delete(&route!(users::destroy, &super_admin)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.assert_model_exists(&super_admin).await;

    app.delete(&route!(users::destroy, &regular)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(users::index)?);
    app.assert_model_missing(&regular).await;

    let second_super_admin = user_with_role(Role::SUPER_ADMIN).await?;
    app.delete(&route!(users::destroy, &super_admin)?)
        .acting_as(&second_super_admin)
        .await
        .assert_redirect_to(route!(users::index)?);
    app.assert_model_missing(&super_admin).await;

    let deleter_only = create!(Role {
        name: "User Deleter",
        slug: "user_deleter",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let delete_perm = app::models::Permission::query()
        .filter(app::models::Permission::slug.eq("users.delete"))
        .first_or_fail()
        .await?;
    deleter_only.permissions().attach(&delete_perm).await?;
    let non_super_deleter = User::factory().create().await?;
    non_super_deleter.roles().attach(&deleter_only).await?;
    assert!(!non_super_deleter.can(UserPolicy::delete, &second_super_admin).await?);

    Ok(())
}

#[laravel::test]
async fn policies_enforce_user_crud_and_role_assignment_abilities(_app: Application) -> laravel::Result<()> {
    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;
    let admin = user_with_role("admin").await?;
    let viewer = user_with_role("viewer").await?;
    let target = User::factory().create().await?;

    assert!(!viewer.can(UserPolicy::view_any, ()).await?);
    assert!(!viewer.can(UserPolicy::create, ()).await?);
    assert!(!viewer.can(UserPolicy::update, &target).await?);
    assert!(!viewer.can(UserPolicy::delete, &target).await?);
    assert!(!viewer.can(UserPolicy::assign_roles, &target).await?);

    assert!(admin.can(UserPolicy::view_any, ()).await?);
    assert!(admin.can(UserPolicy::view, &target).await?);
    assert!(admin.can(UserPolicy::create, ()).await?);
    assert!(admin.can(UserPolicy::update, &target).await?);
    assert!(admin.can(UserPolicy::delete, &target).await?);
    assert!(admin.can(UserPolicy::assign_roles, &target).await?);
    assert!(!admin.can(UserPolicy::update, &super_admin).await?);
    assert!(!admin.can(UserPolicy::delete, &super_admin).await?);
    assert!(!admin.can(UserPolicy::assign_roles, &super_admin).await?);
    assert!(!admin.can(UserPolicy::delete, &admin).await?);

    assert!(super_admin.can(UserPolicy::update, &admin).await?);
    assert!(super_admin.can(UserPolicy::delete, &admin).await?);
    assert!(!super_admin.can(UserPolicy::delete, &super_admin).await?);

    Ok(())
}

#[laravel::test]
async fn non_super_admin_cannot_assign_higher_privilege_role_and_updates_invalidate_sessions(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;
    let operator_role_id = operator_role.id.to_string();

    let role_manager = create!(Role {
        name: "Role Deleter",
        slug: "role_deleter_custom",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let roles_delete_perm = Permission::query()
        .filter(Permission::slug.eq("roles.delete"))
        .first_or_fail()
        .await?;
    role_manager.permissions().attach(&roles_delete_perm).await?;
    let role_manager_id = role_manager.id.to_string();

    let target = create!(User::factory() {
        remember_token: Some(RememberToken::from("test-remember-token-123")),
    })
    .await?;
    assign_role_to_user(&target, "viewer").await?;

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Escalation User"),
            ("email", "escalate@bdrs.local"),
            ("password", "secret12345"),
            ("password_confirmation", "secret12345"),
            ("role_ids[0]", role_manager_id.as_str()),
        ])
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &target)?)
        .acting_as(&admin)
        .form([("role_ids[0]", role_manager_id.as_str())])
        .await
        .assert_forbidden();

    db::table("sessions")
        .insert(values! {
            id: "sess-password-reset-1",
            user_id: target.id as i64,
            payload: "test-payload",
            last_activity: laravel::now(),
        })
        .await?;
    app.assert_database_has("sessions", json!({ "id": "sess-password-reset-1" }))
        .await;

    app.put(&route!(users::update, &target)?)
        .from(&route!(users::edit, &target)?)
        .acting_as(&admin)
        .form([
            ("name", target.name.as_str()),
            ("email", target.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to(route!(users::show, &target)?);

    app.assert_database_missing("sessions", json!({ "id": "sess-password-reset-1" }))
        .await;
    let reloaded_target = User::find_or_fail(target.id).await?;
    assert!(reloaded_target.remember_token.is_none());

    db::table("sessions")
        .insert(values! {
            id: "sess-role-change-1",
            user_id: target.id as i64,
            payload: "test-payload",
            last_activity: laravel::now(),
        })
        .await?;

    app.put(&route!(users::update, &target)?)
        .from(&route!(users::edit, &target)?)
        .acting_as(&admin)
        .form([("role_ids[0]", operator_role_id.as_str())])
        .await
        .assert_redirect_to(route!(users::show, &target)?);

    app.assert_database_missing("sessions", json!({ "id": "sess-role-change-1" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn non_super_admin_cannot_take_over_higher_privileged_user_and_role_or_email_changes_reset_tokens(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let operator_role = Role::query().filter(Role::slug.eq("operator")).first_or_fail().await?;
    let operator_role_id = operator_role.id.to_string();

    let role_deleter = create!(Role {
        name: "Role Deleter Higher",
        slug: "role_deleter_higher",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let roles_delete_perm = Permission::query()
        .filter(Permission::slug.eq("roles.delete"))
        .first_or_fail()
        .await?;
    role_deleter.permissions().attach(&roles_delete_perm).await?;

    let higher_user = User::factory().create().await?;
    higher_user.roles().attach(&role_deleter).await?;

    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;

    app.get("/users/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Create")
        .has_count("roles", 4);

    app.get("/users/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Create")
        .has_count("roles", 5);

    app.get(&route!(users::edit, &higher_user)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &higher_user)?)
        .acting_as(&admin)
        .form([
            ("name", higher_user.name.as_str()),
            ("email", higher_user.email.as_str()),
            ("password", "hijacked-password-123"),
            ("password_confirmation", "hijacked-password-123"),
        ])
        .await
        .assert_forbidden();

    app.put(&route!(users::update, &higher_user)?)
        .acting_as(&admin)
        .form([("role_ids[0]", operator_role_id.as_str())])
        .await
        .assert_forbidden();

    app.delete(&route!(users::destroy, &higher_user)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.assert_model_exists(&higher_user).await;

    let lower_target = create!(User::factory() {
        remember_token: Some(RememberToken::from("remember-before-role-change")),
    })
    .await?;
    assign_role_to_user(&lower_target, "viewer").await?;
    assert!(lower_target.email_verified_at.is_some());

    db::table("sessions")
        .insert(values! {
            id: "sess-role-only-change",
            user_id: lower_target.id as i64,
            payload: "test-payload",
            last_activity: laravel::now(),
        })
        .await?;

    app.put(&route!(users::update, &lower_target)?)
        .from(&route!(users::edit, &lower_target)?)
        .acting_as(&admin)
        .form([("role_ids[0]", operator_role_id.as_str())])
        .await
        .assert_redirect_to(route!(users::show, &lower_target)?);

    app.assert_database_missing("sessions", json!({ "id": "sess-role-only-change" }))
        .await;
    let after_role_change = User::find_or_fail(lower_target.id).await?;
    assert!(after_role_change.remember_token.is_none());

    app.put(&route!(users::update, &lower_target)?)
        .from(&route!(users::edit, &lower_target)?)
        .acting_as(&admin)
        .form([
            ("name", lower_target.name.as_str()),
            ("email", "updated.unverified@bdrs.local"),
        ])
        .await
        .assert_redirect_to(route!(users::show, &lower_target)?);

    let after_email_change = User::find_or_fail(lower_target.id).await?;
    assert_eq!(after_email_change.email, "updated.unverified@bdrs.local");
    assert!(after_email_change.email_verified_at.is_none());

    Ok(())
}
