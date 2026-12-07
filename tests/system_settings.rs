use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{sessions, system_settings};
use app::models::{ReceiptVerificationMode, Role, SystemSetting, SystemSettingPolicy, User};
use laravel::auth::Authorizable;
use laravel::testing::prelude::*;

async fn user_with_role(role_slug: &str) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, role_slug).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_system_settings_routes(app: Application) -> laravel::Result<()> {
    let login_url = route!(sessions::create)?;

    app.get("/settings").await.assert_redirect_to(&login_url);
    app.put("/settings")
        .form([
            ("receipt_verification_mode", "direct_available"),
            ("return_due_warning_days", "2"),
            ("expiry_warning_days", "5"),
            ("default_min_stock_threshold", "5"),
            ("max_room_temp_return_minutes", "30"),
        ])
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn system_settings_auto_creates_singleton_defaults_and_updates_sop(app: Application) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Edit")
        .equals("setting.receipt_verification_mode", "two_step_verification")
        .equals("setting.return_due_warning_days", 2)
        .equals("setting.expiry_warning_days", 5)
        .equals("setting.max_room_temp_return_minutes", 30);

    app.assert_database_count("system_settings", 1).await;

    app.put("/settings")
        .from("/settings")
        .acting_as(&admin)
        .form([
            ("receipt_verification_mode", "direct_available"),
            ("return_due_warning_days", "3"),
            ("expiry_warning_days", "7"),
            ("default_min_stock_threshold", "8"),
            ("enforce_storage_component_match", "true"),
            ("enforce_storage_capacity", "false"),
            ("max_room_temp_return_minutes", "25"),
        ])
        .await
        .assert_redirect_to(route!(system_settings::edit)?);

    let setting = SystemSetting::current().await?;
    assert_eq!(
        setting.receipt_verification_mode,
        ReceiptVerificationMode::DirectAvailable
    );
    assert_eq!(setting.return_due_warning_days, 3);
    assert_eq!(setting.expiry_warning_days, 7);
    assert_eq!(setting.default_min_stock_threshold, 8);
    assert!(setting.enforce_storage_component_match);
    assert!(!setting.enforce_storage_capacity);
    assert_eq!(setting.max_room_temp_return_minutes, 25);
    assert_eq!(setting.updated_by, Some(admin.id));

    app.assert_database_count("system_settings", 1).await;

    // Out-of-range values fail validation
    app.put("/settings")
        .from("/settings")
        .acting_as(&admin)
        .form([
            ("receipt_verification_mode", "invalid_mode"),
            ("return_due_warning_days", "-1"),
            ("expiry_warning_days", "120"),
            ("default_min_stock_threshold", "5"),
            ("max_room_temp_return_minutes", "2"),
        ])
        .await
        .assert_redirect_back_with_errors(&[
            "receipt_verification_mode",
            "return_due_warning_days",
            "expiry_warning_days",
            "max_room_temp_return_minutes",
        ]);

    Ok(())
}

#[laravel::test]
async fn system_settings_enforce_view_and_update_permissions(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("viewer").await?;
    let operator = user_with_role("operator").await?;
    let super_admin = user_with_role(Role::SUPER_ADMIN).await?;

    assert!(!viewer.can(SystemSettingPolicy::view, ()).await?);
    assert!(operator.can(SystemSettingPolicy::view, ()).await?);
    assert!(!operator.can(SystemSettingPolicy::update, ()).await?);
    assert!(super_admin.can(SystemSettingPolicy::update, ()).await?);

    app.get("/settings").acting_as(&viewer).await.assert_forbidden();
    app.get("/settings").acting_as(&operator).await.assert_ok();
    app.put("/settings")
        .acting_as(&operator)
        .form([
            ("receipt_verification_mode", "direct_available"),
            ("return_due_warning_days", "2"),
            ("expiry_warning_days", "5"),
            ("default_min_stock_threshold", "5"),
            ("max_room_temp_return_minutes", "30"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}
