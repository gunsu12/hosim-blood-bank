use app::actions::seed_blood_components::seed_blood_components;
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::models::{
    AboGroup, BloodComponent, BloodUnit, BloodUnitStatus, Rhesus, Role, Storage, StorageType, Supplier, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn dashboard_displays_real_blood_stock_kpis_and_return_alerts(app: Application) -> laravel::Result<()> {
    seed_rbac().await?;
    seed_blood_components().await?;

    let user = User::factory().create().await?;
    assign_role_to_user(&user, Role::SUPER_ADMIN).await?;

    let supplier = Supplier::factory().create().await?;
    let chiller = create!(Storage::factory() {
        storage_type: StorageType::Chiller,
    })
    .await?;
    let prc = BloodComponent::query()
        .filter(BloodComponent::code.eq("PRC"))
        .first_or_fail()
        .await?;

    let now = laravel::now();
    let soon_return_date = now.date().checked_add(1.day()).expect("valid date");

    create!(BloodUnit::factory() {
        bag_number: "DASH-BAG-01",
        supplier: &supplier,
        blood_component: &prc,
        storage: &chiller,
        abo_group: AboGroup::A,
        rhesus: Rhesus::Positive,
        return_due_date: Some(soon_return_date),
        status: BloodUnitStatus::Available,
        creator: &user,
    })
    .await?;

    create!(BloodUnit::factory() {
        bag_number: "DASH-BAG-02",
        supplier: &supplier,
        blood_component: &prc,
        storage: &chiller,
        abo_group: AboGroup::O,
        rhesus: Rhesus::Negative,
        status: BloodUnitStatus::Quarantined,
        creator: &user,
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("kpis.total_available", 1)
        .equals("kpis.pending_verification_units", 1)
        .equals("kpis.return_due_soon_count", 1)
        .equals("kpis.critical_blood_groups_count", 1)
        .equals("can_view_stock", true)
        .has_count("blood_group_stock", 8)
        .equals("blood_group_stock.0.label", "A+")
        .equals("blood_group_stock.0.count", 1)
        .equals("blood_group_stock.0.status", "critical")
        .has_count("priority_alerts", 1)
        .equals("priority_alerts.0.bag_number", "DASH-BAG-01");

    Ok(())
}

#[laravel::test]
async fn dashboard_hides_blood_stock_data_without_view_permission(app: Application) -> laravel::Result<()> {
    seed_rbac().await?;
    seed_blood_components().await?;

    let roleless = User::factory().create().await?;
    BloodUnit::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&roleless)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("can_view_stock", false)
        .equals("can_view_receipts", false)
        .equals("kpis", serde_json::Value::Null)
        .has_count("blood_group_stock", 0)
        .has_count("component_stock", 0)
        .has_count("priority_alerts", 0)
        .has_count("recent_movements", 0);

    Ok(())
}
