use app::actions::seed_blood_components::seed_blood_components;
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{blood_components, sessions};
use app::models::{BloodComponent, BloodComponentPolicy, BloodUnit, Role, StorageType, User};
use laravel::auth::Authorizable;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_role(role_slug: &str) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, role_slug).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_blood_component_routes(app: Application) -> laravel::Result<()> {
    let component = BloodComponent::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/blood-components").await.assert_redirect_to(&login_url);
    app.get("/blood-components/create").await.assert_redirect_to(&login_url);
    app.post("/blood-components")
        .form([
            ("code", "WB"),
            ("name", "Whole Blood"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "2"),
            ("max_temp_c", "6"),
            ("default_shelf_life_days", "35"),
            ("min_stock_threshold", "5"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(blood_components::show, &component)?)
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(blood_components::edit, &component)?)
        .await
        .assert_redirect_to(&login_url);
    app.put(&route!(blood_components::update, &component)?)
        .form([
            ("code", "WB"),
            ("name", "Whole Blood"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "2"),
            ("max_temp_c", "6"),
            ("default_shelf_life_days", "35"),
            ("min_stock_threshold", "5"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.delete(&route!(blood_components::destroy, &component)?)
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn seed_blood_components_is_idempotent_and_populates_standard_components(
    app: Application,
) -> laravel::Result<()> {
    let first = seed_blood_components().await?;
    assert_eq!(first.total, 8);
    assert_eq!(first.created, 8);
    assert_eq!(first.updated, 0);

    let second = seed_blood_components().await?;
    assert_eq!(second.total, 8);
    assert_eq!(second.created, 0);
    assert_eq!(second.updated, 8);

    app.assert_database_count("blood_components", 8).await;

    let tc = BloodComponent::query()
        .filter(BloodComponent::code.eq("TC"))
        .first_or_fail()
        .await?;
    assert_eq!(tc.required_storage_type, StorageType::PlateletAgitator);
    assert!(!tc.is_returnable);

    Ok(())
}

#[laravel::test]
async fn users_can_crud_filter_and_validate_blood_components(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;

    app.get("/blood-components/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("blood-components/Create");

    app.post("/blood-components")
        .from("/blood-components/create")
        .acting_as(&admin)
        .form([
            ("code", "prc"),
            ("name", "Packed Red Cells"),
            ("isbt_code", "e0325"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "2"),
            ("max_temp_c", "6"),
            ("default_shelf_life_days", "35"),
            ("default_volume_ml", "250"),
            ("min_stock_threshold", "10"),
            ("is_returnable", "true"),
            ("is_active", "true"),
            ("description", "Sel darah merah pekat"),
        ])
        .await
        .assert_redirect_to(route!(blood_components::index)?);

    let prc = BloodComponent::query()
        .filter(BloodComponent::code.eq("PRC"))
        .first_or_fail()
        .await?;
    assert_eq!(prc.isbt_code.as_deref(), Some("E0325"));
    assert!(prc.is_returnable);
    assert!(prc.is_active);

    // Duplicate code is rejected
    app.post("/blood-components")
        .from("/blood-components/create")
        .acting_as(&admin)
        .form([
            ("code", "PRC"),
            ("name", "Duplikat"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "2"),
            ("max_temp_c", "6"),
            ("default_shelf_life_days", "35"),
            ("min_stock_threshold", "5"),
        ])
        .await
        .assert_redirect_back_with_errors(&["code"]);

    // Inverted temperature range is rejected
    app.post("/blood-components")
        .from("/blood-components/create")
        .acting_as(&admin)
        .form([
            ("code", "PRC_BAD_TEMP"),
            ("name", "Suhu Terbalik"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "10"),
            ("max_temp_c", "2"),
            ("default_shelf_life_days", "35"),
            ("min_stock_threshold", "5"),
        ])
        .await
        .assert_redirect_back_with_errors(&["max_temp_c"]);

    // Filter by storage type & search
    app.get("/blood-components?search=E0325&required_storage_type=chiller&is_active=true")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("blood-components/Index")
        .has_count("components.data", 1)
        .equals("components.data.0.id", prc.id.to_string());

    // Show & update ignoring self unique code
    app.get(&route!(blood_components::show, &prc)?)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("blood-components/Show")
        .equals("component.code", "PRC");

    app.put(&route!(blood_components::update, &prc)?)
        .from(&route!(blood_components::edit, &prc)?)
        .acting_as(&admin)
        .form([
            ("code", "PRC"),
            ("name", "Packed Red Cells SAGM"),
            ("required_storage_type", "chiller"),
            ("min_temp_c", "2.00"),
            ("max_temp_c", "6.00"),
            ("default_shelf_life_days", "42"),
            ("min_stock_threshold", "12"),
            ("is_returnable", "true"),
            ("is_active", "true"),
        ])
        .await
        .assert_redirect_to(route!(blood_components::show, &prc)?);

    let updated = BloodComponent::find_or_fail(prc.id).await?;
    assert_eq!(updated.name, "Packed Red Cells SAGM");
    assert_eq!(updated.default_shelf_life_days, 42);

    // Delete
    app.delete(&route!(blood_components::destroy, &updated)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(blood_components::index)?);
    app.assert_model_missing(&updated).await;

    Ok(())
}

#[laravel::test]
async fn blood_component_policies_enforce_permissions(_app: Application) -> laravel::Result<()> {
    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;
    let viewer = user_with_role("viewer").await?;
    let roleless = User::factory().create().await?;
    let component = BloodComponent::factory().create().await?;

    assert!(!roleless.can(BloodComponentPolicy::view_any, ()).await?);
    assert!(viewer.can(BloodComponentPolicy::view_any, ()).await?);
    assert!(viewer.can(BloodComponentPolicy::view, &component).await?);
    assert!(!viewer.can(BloodComponentPolicy::create, ()).await?);
    assert!(!viewer.can(BloodComponentPolicy::update, &component).await?);
    assert!(!viewer.can(BloodComponentPolicy::delete, &component).await?);

    assert!(super_admin.can(BloodComponentPolicy::create, ()).await?);
    assert!(super_admin.can(BloodComponentPolicy::update, &component).await?);
    assert!(super_admin.can(BloodComponentPolicy::delete, &component).await?);

    Ok(())
}

#[laravel::test]
async fn referenced_blood_component_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let component = BloodComponent::factory().create().await?;
    create!(BloodUnit::factory() {
        blood_component: &component,
    })
    .await?;

    app.delete(&route!(blood_components::destroy, &component)?)
        .from(&route!(blood_components::show, &component)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(blood_components::show, &component)?);

    app.assert_model_exists(&component).await;

    Ok(())
}
