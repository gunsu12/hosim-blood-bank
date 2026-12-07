use app::actions::seed_blood_components::seed_blood_components;
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{blood_receipts, sessions};
use app::models::{
    BloodComponent, BloodReceipt, BloodReceiptPolicy, BloodReceiptStatus, BloodUnit, BloodUnitMovement,
    BloodUnitMovementType, BloodUnitStatus, ReceiptVerificationMode, Role, Storage, StorageType, Supplier,
    SystemSetting, User,
};
use laravel::auth::Authorizable;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn user_with_role(role_slug: &str) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, role_slug).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_blood_receipt_routes(app: Application) -> laravel::Result<()> {
    let receipt = BloodReceipt::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/blood-receipts").await.assert_redirect_to(&login_url);
    app.get("/blood-receipts/create").await.assert_redirect_to(&login_url);
    app.get(&route!(blood_receipts::show, &receipt)?)
        .await
        .assert_redirect_to(&login_url);
    app.post(format!("/blood-receipts/{}/verifications", receipt.id))
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn two_step_receipt_verification_promotes_eligible_units_and_keeps_defective_quarantined(
    app: Application,
) -> laravel::Result<()> {
    let operator = user_with_role("operator").await?;
    seed_blood_components().await?;

    let supplier = create!(Supplier::factory() {
        default_retention_days: Some(7),
        default_return_before_expiry_days: Some(10),
    })
    .await?;
    let supplier_uuid = supplier.uuid.to_string();

    let prc = BloodComponent::query()
        .filter(BloodComponent::code.eq("PRC"))
        .first_or_fail()
        .await?;
    let prc_id = prc.id.to_string();

    let chiller = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
        capacity: Some(50),
    })
    .await?;
    let chiller_id = chiller.id.to_string();

    // Default SOP is two_step_verification
    app.post("/blood-receipts")
        .from("/blood-receipts/create")
        .acting_as(&operator)
        .form([
            ("supplier_uuid", supplier_uuid.as_str()),
            ("delivery_note_number", "SJ-PMI-2026-01"),
            ("supply_scheme", "dropping"),
            ("received_at", "2026-12-07T08:00"),
            ("arrival_temp_c", "4.50"),
            ("transport_condition", "good"),
            ("delivered_by", "Kurir PMI"),
        ])
        .await;

    let receipt = BloodReceipt::query()
        .filter(BloodReceipt::delivery_note_number.eq("SJ-PMI-2026-01"))
        .first_or_fail()
        .await?;
    assert_eq!(receipt.status, BloodReceiptStatus::Draft);
    assert_eq!(receipt.retention_days, Some(7));
    assert_eq!(
        receipt.return_due_date.map(|d| d.to_string()).as_deref(),
        Some("2026-12-14")
    );

    let receipt_id = receipt.id.to_string();

    // Unit 1: eligible -> stays Quarantined while receipt is Draft
    app.post("/blood-units")
        .acting_as(&operator)
        .form([
            ("bag_number", "BAG-OK-01"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_receipt_id", receipt_id.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_id.as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
            ("imltd_status", "non_reactive"),
            ("physical_check_status", "pass"),
        ])
        .await;

    // Unit 2: reactive IMLTD -> stays Quarantined even after receipt verification
    app.post("/blood-units")
        .acting_as(&operator)
        .form([
            ("bag_number", "BAG-REACTIVE-02"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_receipt_id", receipt_id.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
            ("imltd_status", "reactive"),
            ("physical_check_status", "pass"),
        ])
        .await;

    let unit_ok = BloodUnit::query()
        .filter(BloodUnit::bag_number.eq("BAG-OK-01"))
        .first_or_fail()
        .await?;
    assert_eq!(unit_ok.status, BloodUnitStatus::Quarantined);
    // return_due_date auto-computed as min(2026-12-14, 2027-01-09 - 10d) = 2026-12-14
    assert_eq!(
        unit_ok.return_due_date.map(|d| d.to_string()).as_deref(),
        Some("2026-12-14")
    );

    // Deleting receipt with units is blocked
    app.delete(&route!(blood_receipts::destroy, &receipt)?)
        .from(&route!(blood_receipts::show, &receipt)?)
        .acting_as(&operator)
        .await
        .assert_redirect_to(route!(blood_receipts::show, &receipt)?);
    app.assert_model_exists(&receipt).await;

    // Verify receipt -> unit_ok becomes Available, unit_reactive remains Quarantined
    app.post(format!("/blood-receipts/{}/verifications", receipt.id))
        .acting_as(&operator)
        .await
        .assert_redirect_to(route!(blood_receipts::show, &receipt)?);

    let verified_receipt = BloodReceipt::find_or_fail(receipt.id).await?;
    assert_eq!(verified_receipt.status, BloodReceiptStatus::Verified);
    assert_eq!(verified_receipt.verified_by, Some(operator.id));

    let reloaded_ok = BloodUnit::find_or_fail(unit_ok.id).await?;
    assert_eq!(reloaded_ok.status, BloodUnitStatus::Available);

    let reloaded_reactive = BloodUnit::query()
        .filter(BloodUnit::bag_number.eq("BAG-REACTIVE-02"))
        .first_or_fail()
        .await?;
    assert_eq!(reloaded_reactive.status, BloodUnitStatus::Quarantined);

    let release_moves = BloodUnitMovement::query()
        .filter(BloodUnitMovement::blood_unit_id.eq(unit_ok.id))
        .filter(BloodUnitMovement::action_type.eq(BloodUnitMovementType::ReleaseToAvailable))
        .count()
        .await?;
    assert_eq!(release_moves, 1);

    Ok(())
}

#[laravel::test]
async fn direct_available_setting_auto_verifies_receipt_and_units(app: Application) -> laravel::Result<()> {
    let admin = user_with_role(Role::SUPER_ADMIN).await?;
    seed_blood_components().await?;

    let mut setting = SystemSetting::current().await?;
    update!(setting {
        receipt_verification_mode: ReceiptVerificationMode::DirectAvailable,
    })
    .await?;

    let supplier = Supplier::factory().create().await?;
    let supplier_uuid = supplier.uuid.to_string();
    let prc = BloodComponent::query()
        .filter(BloodComponent::code.eq("PRC"))
        .first_or_fail()
        .await?;
    let prc_id = prc.id.to_string();
    let chiller = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
    })
    .await?;
    let chiller_id = chiller.id.to_string();

    app.post("/blood-receipts")
        .acting_as(&admin)
        .form([
            ("supplier_uuid", supplier_uuid.as_str()),
            ("delivery_note_number", "SJ-DIRECT-01"),
            ("supply_scheme", "dropping"),
            ("received_at", "2026-12-07T09:00"),
            ("transport_condition", "good"),
        ])
        .await;

    let receipt = BloodReceipt::query()
        .filter(BloodReceipt::delivery_note_number.eq("SJ-DIRECT-01"))
        .first_or_fail()
        .await?;
    assert_eq!(receipt.status, BloodReceiptStatus::Verified);

    let receipt_id = receipt.id.to_string();
    app.post("/blood-units")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-DIRECT-01"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_receipt_id", receipt_id.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_id.as_str()),
            ("abo_group", "B"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
        ])
        .await;

    let unit = BloodUnit::query()
        .filter(BloodUnit::bag_number.eq("BAG-DIRECT-01"))
        .first_or_fail()
        .await?;
    assert_eq!(unit.status, BloodUnitStatus::Available);

    Ok(())
}

#[laravel::test]
async fn blood_receipt_policies_enforce_permissions(_app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("viewer").await?;
    let operator = user_with_role("operator").await?;
    let receipt = BloodReceipt::factory().create().await?;

    assert!(viewer.can(BloodReceiptPolicy::view_any, ()).await?);
    assert!(!viewer.can(BloodReceiptPolicy::create, ()).await?);
    assert!(!viewer.can(BloodReceiptPolicy::verify, &receipt).await?);

    assert!(operator.can(BloodReceiptPolicy::create, ()).await?);
    assert!(operator.can(BloodReceiptPolicy::verify, &receipt).await?);

    Ok(())
}

#[laravel::test]
async fn verified_receipts_cannot_be_edited_or_updated(app: Application) -> laravel::Result<()> {
    let operator = user_with_role("operator").await?;
    let supplier = Supplier::factory().create().await?;
    let other_supplier = Supplier::factory().create().await?;
    let verified = create!(BloodReceipt::factory().verified() {
        supplier: &supplier,
        receiver: &operator,
        delivery_note_number: Some("SJ-LOCKED".to_owned()),
    })
    .await?;

    app.get(&route!(blood_receipts::edit, &verified)?)
        .acting_as(&operator)
        .await
        .assert_redirect_to(route!(blood_receipts::show, &verified)?);

    app.put(&route!(blood_receipts::update, &verified)?)
        .from(&route!(blood_receipts::show, &verified)?)
        .acting_as(&operator)
        .form([
            ("supplier_uuid", other_supplier.uuid.to_string().as_str()),
            ("delivery_note_number", "SJ-TAMPERED"),
            ("supply_scheme", "dropping"),
            ("received_at", "2026-12-07T10:00"),
            ("transport_condition", "good"),
        ])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    let reloaded = BloodReceipt::find_or_fail(verified.id).await?;
    assert_eq!(reloaded.supplier_uuid, supplier.uuid);
    assert_eq!(reloaded.delivery_note_number.as_deref(), Some("SJ-LOCKED"));

    Ok(())
}
