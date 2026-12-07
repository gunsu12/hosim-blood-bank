use app::actions::seed_blood_components::seed_blood_components;
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{blood_units, sessions};
use app::models::{
    BloodComponent, BloodReceipt, BloodReceiptStatus, BloodUnit, BloodUnitMovement, BloodUnitMovementType,
    BloodUnitPolicy, BloodUnitStatus, ImltdStatus, Permission, ReceiptVerificationMode, Role, Storage, StorageStatus,
    StorageType, Supplier, SystemSetting, User,
};
use laravel::auth::Authorizable;
use laravel::model::{create, update};
use laravel::prelude::Dates;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn user_with_role(role_slug: &str) -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, role_slug).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_blood_unit_routes(app: Application) -> laravel::Result<()> {
    let unit = BloodUnit::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/blood-units").await.assert_redirect_to(&login_url);
    app.get("/blood-units/create").await.assert_redirect_to(&login_url);
    app.get(&route!(blood_units::show, &unit)?)
        .await
        .assert_redirect_to(&login_url);
    app.post(format!("/blood-units/{}/moves", unit.id))
        .await
        .assert_redirect_to(&login_url);
    app.post(format!("/blood-units/{}/statuses", unit.id))
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn blood_units_enforce_uniqueness_dates_storage_guards_moves_and_statuses(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with_role(Role::SUPER_ADMIN).await?;
    seed_blood_components().await?;

    let mut setting = SystemSetting::current().await?;
    update!(setting {
        receipt_verification_mode: ReceiptVerificationMode::DirectAvailable,
        enforce_storage_component_match: true,
        enforce_storage_capacity: true,
    })
    .await?;

    let supplier = Supplier::factory().create().await?;
    let supplier_uuid = supplier.uuid.to_string();

    let prc = BloodComponent::query()
        .filter(BloodComponent::code.eq("PRC"))
        .first_or_fail()
        .await?;
    let prc_id = prc.id.to_string();

    let chiller_one = create!(Storage::factory() {
        name: "Chiller Kapasitas 1",
        storage_type: StorageType::Chiller,
        capacity: Some(1),
        status: StorageStatus::Active,
    })
    .await?;
    let chiller_one_id = chiller_one.id.to_string();

    let chiller_two = create!(Storage::factory() {
        name: "Chiller Cadangan",
        storage_type: StorageType::Chiller,
        capacity: Some(10),
        status: StorageStatus::Active,
    })
    .await?;
    let chiller_two_id = chiller_two.id.to_string();

    let freezer = create!(Storage::factory() {
        name: "Plasma Freezer",
        storage_type: StorageType::Freezer,
        capacity: Some(10),
        status: StorageStatus::Active,
    })
    .await?;
    let freezer_id = freezer.id.to_string();

    // 1. Mismatch storage type (PRC into Freezer) is rejected
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-100"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", freezer_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
        ])
        .await
        .assert_redirect_back_with_errors(&["storage_id"]);

    // 2. return_due_date >= expires_at is rejected
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-100"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_one_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
            ("return_due_date", "2027-01-10"),
        ])
        .await
        .assert_redirect_back_with_errors(&["return_due_date"]);

    // 3. Valid creation succeeds & writes Receive movement
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "bag-100"),
            ("division_code", "a0"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_one_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "125"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
            ("return_due_date", "2026-12-20"),
        ])
        .await;

    let unit = BloodUnit::query()
        .filter(BloodUnit::bag_number.eq("BAG-100"))
        .filter(BloodUnit::division_code.eq("A0"))
        .first_or_fail()
        .await?;
    assert_eq!(unit.status, BloodUnitStatus::Available);

    // 4. Duplicate (bag_number, division_code) rejected
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-100"),
            ("division_code", "A0"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_two_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "125"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
        ])
        .await
        .assert_redirect_back_with_errors(&["bag_number"]);

    // 5. Capacity enforcement on chiller_one (capacity = 1) rejects another bag in chiller_one
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-100"),
            ("division_code", "B0"),
            ("supplier_uuid", supplier_uuid.as_str()),
            ("blood_component_id", prc_id.as_str()),
            ("storage_id", chiller_one_id.as_str()),
            ("abo_group", "A"),
            ("rhesus", "positive"),
            ("volume_ml", "125"),
            ("collected_at", "2026-12-05T08:00"),
            ("expires_at", "2027-01-09T23:59"),
        ])
        .await
        .assert_redirect_back_with_errors(&["storage_id"]);

    // 6. Move unit from chiller_one to chiller_two
    app.post(format!("/blood-units/{}/moves", unit.id))
        .from(&route!(blood_units::show, &unit)?)
        .acting_as(&admin)
        .form([
            ("storage_id", chiller_two_id.as_str()),
            ("shelf_position", "Rak 3 - C2"),
            ("reason", "Penataan stok FEFO"),
        ])
        .await
        .assert_redirect_to(route!(blood_units::show, &unit)?);

    let moved = BloodUnit::find_or_fail(unit.id).await?;
    assert_eq!(moved.storage_id, Some(chiller_two.id));
    assert_eq!(moved.shelf_position.as_deref(), Some("Rak 3 - C2"));

    // 7. Quarantine requires reason
    app.post(format!("/blood-units/{}/statuses", unit.id))
        .from(&route!(blood_units::show, &unit)?)
        .acting_as(&admin)
        .form([("status", "quarantined"), ("reason", "")])
        .await
        .assert_redirect_back_with_errors(&["reason"]);

    app.post(format!("/blood-units/{}/statuses", unit.id))
        .from(&route!(blood_units::show, &unit)?)
        .acting_as(&admin)
        .form([("status", "quarantined"), ("reason", "Cek ulang selang")])
        .await
        .assert_redirect_to(route!(blood_units::show, &unit)?);

    // 8. Discard clears storage_id and logs Discard movement
    app.post(format!("/blood-units/{}/statuses", unit.id))
        .from(&route!(blood_units::show, &unit)?)
        .acting_as(&admin)
        .form([("status", "discarded"), ("reason", "Kerusakan segel")])
        .await
        .assert_redirect_to(route!(blood_units::show, &unit)?);

    let discarded = BloodUnit::find_or_fail(unit.id).await?;
    assert_eq!(discarded.status, BloodUnitStatus::Discarded);
    assert!(discarded.storage_id.is_none());

    let movements = BloodUnitMovement::query()
        .filter(BloodUnitMovement::blood_unit_id.eq(unit.id))
        .get()
        .await?;
    assert_eq!(movements.len(), 4);
    assert!(
        movements
            .iter()
            .any(|m| m.action_type == BloodUnitMovementType::Discard)
    );

    Ok(())
}

#[laravel::test]
async fn blood_unit_policies_enforce_discard_and_quarantine(_app: Application) -> laravel::Result<()> {
    let operator = user_with_role("operator").await?;
    let admin = user_with_role("admin").await?;
    let unit = BloodUnit::factory().create().await?;

    assert!(operator.can(BloodUnitPolicy::create, ()).await?);
    assert!(operator.can(BloodUnitPolicy::move_storage, &unit).await?);
    assert!(operator.can(BloodUnitPolicy::quarantine, &unit).await?);
    assert!(!operator.can(BloodUnitPolicy::discard, &unit).await?);

    assert!(admin.can(BloodUnitPolicy::discard, &unit).await?);

    Ok(())
}

#[laravel::test]
async fn blood_unit_status_endpoint_enforces_authorization_and_manual_targets(app: Application) -> laravel::Result<()> {
    let viewer = user_with_role("viewer").await?;
    let admin = user_with_role("admin").await?;
    let unit = BloodUnit::factory().create().await?;

    // Viewer gets 403 (not 422 validation error leak) even with blank reason
    app.post(format!("/blood-units/{}/statuses", unit.id))
        .acting_as(&viewer)
        .form([("status", "quarantined"), ("reason", "")])
        .await
        .assert_forbidden();

    // Disallowed non-manual target (`reserved`) is rejected cleanly
    app.post(format!("/blood-units/{}/statuses", unit.id))
        .from(&route!(blood_units::show, &unit)?)
        .acting_as(&admin)
        .form([("status", "reserved"), ("reason", "Bypass crossmatch")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    let reloaded = BloodUnit::find_or_fail(unit.id).await?;
    assert_eq!(reloaded.status, BloodUnitStatus::Available);

    Ok(())
}

#[laravel::test]
async fn blood_unit_creation_rejects_rejected_receipt_mismatched_supplier_and_inactive_component(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with_role("admin").await?;
    let supplier_a = Supplier::factory().create().await?;
    let supplier_b = Supplier::factory().create().await?;
    let active_component = BloodComponent::factory().create().await?;
    let inactive_component = BloodComponent::factory().inactive().create().await?;
    let chiller = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
        status: StorageStatus::Active,
    })
    .await?;

    let receipt = create!(BloodReceipt::factory() {
        supplier: &supplier_a,
        receiver: &admin,
    })
    .await?;
    let rejected_receipt = create!(BloodReceipt::factory() {
        supplier: &supplier_a,
        receiver: &admin,
        status: BloodReceiptStatus::Rejected,
    })
    .await?;

    let now = laravel::now();
    let collected_at = now.checked_sub(1.day()).expect("valid").format("%Y-%m-%dT%H:%M");
    let expires_at = now.checked_add(30.days()).expect("valid").format("%Y-%m-%dT%H:%M");

    // 1. Rejected receipt is refused
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-REJ-01"),
            ("supplier_uuid", supplier_a.uuid.to_string().as_str()),
            ("blood_receipt_id", rejected_receipt.id.to_string().as_str()),
            ("blood_component_id", active_component.id.to_string().as_str()),
            ("storage_id", chiller.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["blood_receipt_id"]);

    // 2. Supplier mismatch with receipt is refused
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-MIS-01"),
            ("supplier_uuid", supplier_b.uuid.to_string().as_str()),
            ("blood_receipt_id", receipt.id.to_string().as_str()),
            ("blood_component_id", active_component.id.to_string().as_str()),
            ("storage_id", chiller.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["supplier_uuid"]);

    // 3. Inactive blood component is refused
    app.post("/blood-units")
        .from("/blood-units/create")
        .acting_as(&admin)
        .form([
            ("bag_number", "BAG-INACT-01"),
            ("supplier_uuid", supplier_a.uuid.to_string().as_str()),
            ("blood_component_id", inactive_component.id.to_string().as_str()),
            ("storage_id", chiller.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["blood_component_id"]);

    Ok(())
}

#[laravel::test]
async fn blood_unit_update_enforces_move_permission_auto_quarantine_and_terminal_immutability(
    app: Application,
) -> laravel::Result<()> {
    seed_rbac().await?;

    let update_only_role = create!(Role {
        name: "Editor Tanpa Pindah",
        slug: "unit_editor_no_move",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let update_perm = Permission::query()
        .filter(Permission::slug.eq("blood_units.update"))
        .first_or_fail()
        .await?;
    let view_perm = Permission::query()
        .filter(Permission::slug.eq("blood_units.view"))
        .first_or_fail()
        .await?;
    update_only_role
        .permissions()
        .sync(&[view_perm.id, update_perm.id])
        .await?;

    let editor = User::factory().create().await?;
    assign_role_to_user(&editor, "unit_editor_no_move").await?;

    let admin = user_with_role("admin").await?;
    let supplier = Supplier::factory().create().await?;
    let component = BloodComponent::factory().create().await?;
    let chiller_a = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
        status: StorageStatus::Active,
    })
    .await?;
    let chiller_b = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
        status: StorageStatus::Active,
    })
    .await?;

    let unit = create!(BloodUnit::factory() {
        supplier: &supplier,
        blood_component: &component,
        storage: &chiller_a,
        status: BloodUnitStatus::Available,
        creator: &admin,
    })
    .await?;

    let now = laravel::now();
    let collected_at = now.checked_sub(1.day()).expect("valid").format("%Y-%m-%dT%H:%M");
    let expires_at = now.checked_add(30.days()).expect("valid").format("%Y-%m-%dT%H:%M");

    // 1. User with blood_units.update but without blood_units.move cannot change storage_id via PUT
    app.put(&route!(blood_units::update, &unit)?)
        .from(&route!(blood_units::edit, &unit)?)
        .acting_as(&editor)
        .form([
            ("bag_number", unit.bag_number.as_str()),
            ("division_code", unit.division_code.as_str()),
            ("supplier_uuid", supplier.uuid.to_string().as_str()),
            ("blood_component_id", component.id.to_string().as_str()),
            ("storage_id", chiller_b.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
            ("imltd_status", "non_reactive"),
            ("physical_check_status", "pass"),
        ])
        .await
        .assert_forbidden();

    let still_in_a = BloodUnit::find_or_fail(unit.id).await?;
    assert_eq!(still_in_a.storage_id, Some(chiller_a.id));

    // 2. Authorized user moving storage + setting imltd_status=reactive via PUT logs MoveStorage + auto-Quarantine
    app.put(&route!(blood_units::update, &unit)?)
        .from(&route!(blood_units::edit, &unit)?)
        .acting_as(&admin)
        .form([
            ("bag_number", unit.bag_number.as_str()),
            ("division_code", unit.division_code.as_str()),
            ("supplier_uuid", supplier.uuid.to_string().as_str()),
            ("blood_component_id", component.id.to_string().as_str()),
            ("storage_id", chiller_b.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
            ("imltd_status", "reactive"),
            ("physical_check_status", "pass"),
        ])
        .await
        .assert_redirect_to(route!(blood_units::show, &unit)?);

    let updated = BloodUnit::find_or_fail(unit.id).await?;
    assert_eq!(updated.storage_id, Some(chiller_b.id));
    assert_eq!(updated.imltd_status, ImltdStatus::Reactive);
    assert_eq!(updated.status, BloodUnitStatus::Quarantined);

    let movements = BloodUnitMovement::query()
        .filter(BloodUnitMovement::blood_unit_id.eq(unit.id))
        .get()
        .await?;
    assert!(
        movements
            .iter()
            .any(|m| m.action_type == BloodUnitMovementType::MoveStorage)
    );
    assert!(
        movements
            .iter()
            .any(|m| m.action_type == BloodUnitMovementType::Quarantine)
    );

    // 3. Terminal (discarded) unit cannot be edited via edit page or updated via PUT
    let discarded = create!(BloodUnit::factory() {
        supplier: &supplier,
        blood_component: &component,
        storage_id: None::<laravel::str::Uuid>,
        status: BloodUnitStatus::Discarded,
        creator: &admin,
    })
    .await?;

    app.get(&route!(blood_units::edit, &discarded)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(blood_units::show, &discarded)?);

    app.put(&route!(blood_units::update, &discarded)?)
        .from(&route!(blood_units::show, &discarded)?)
        .acting_as(&admin)
        .form([
            ("bag_number", "TAMPERED-BAG"),
            ("division_code", discarded.division_code.as_str()),
            ("supplier_uuid", supplier.uuid.to_string().as_str()),
            ("blood_component_id", component.id.to_string().as_str()),
            ("abo_group", "O"),
            ("rhesus", "positive"),
            ("volume_ml", "250"),
            ("collected_at", collected_at.as_str()),
            ("expires_at", expires_at.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["bag_number"]);

    Ok(())
}
