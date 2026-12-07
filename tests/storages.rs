use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{sessions, storages};
use app::models::{BloodUnit, Location, Role, Storage, StoragePolicy, StorageType, User};
use laravel::auth::Authorizable;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn super_admin_user() -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, Role::SUPER_ADMIN).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_from_storage_routes(app: Application) -> laravel::Result<()> {
    let storage = Storage::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/storages").await.assert_redirect_to(&login_url);
    app.get("/storages/create").await.assert_redirect_to(&login_url);
    app.post("/storages")
        .form([
            ("name", "Chiller 01"),
            ("location_id", &storage.location_id.to_string()),
            ("type", "chiller"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(storages::show, &storage)?)
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(storages::edit, &storage)?)
        .await
        .assert_redirect_to(&login_url);
    app.put(&route!(storages::update, &storage)?)
        .form([
            ("name", "Chiller 02"),
            ("location_id", &storage.location_id.to_string()),
            ("type", "chiller"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.delete(&route!(storages::destroy, &storage)?)
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn users_can_list_search_and_filter_storages(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let utama = create!(Location {
        name: "Ruang Utama",
        description: None::<String>,
    })
    .await?;
    let igd = create!(Location {
        name: "Depo IGD",
        description: None::<String>,
    })
    .await?;

    let chiller = create!(Storage {
        location: &utama,
        name: "Blood Bank Chiller 01",
        description: Some("Suhu +4C".to_owned()),
        storage_type: StorageType::Chiller,
    })
    .await?;
    let freezer = create!(Storage {
        location: &utama,
        name: "Plasma Freezer F1",
        description: Some("Untuk FFP -30C".to_owned()),
        storage_type: StorageType::Freezer,
    })
    .await?;
    let cool_box = create!(Storage {
        location: &igd,
        name: "Cool Box Transport 02",
        description: None::<String>,
        storage_type: StorageType::CoolBox,
    })
    .await?;

    app.get("/storages")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Index")
        .has_count("storages.data", 3)
        .has_count("locations", 2);

    app.get("/storages?search=FFP")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Index")
        .has_count("storages.data", 1)
        .equals("storages.data.0.id", freezer.id.to_string());

    app.get(format!("/storages?location_id={}", igd.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Index")
        .has_count("storages.data", 1)
        .equals("storages.data.0.id", cool_box.id.to_string())
        .equals("storages.data.0.location.name", "Depo IGD");

    app.get("/storages?type=chiller")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Index")
        .has_count("storages.data", 1)
        .equals("storages.data.0.id", chiller.id.to_string())
        .equals("filters.type", "chiller");

    Ok(())
}

#[laravel::test]
async fn users_can_view_create_and_store_a_storage(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let location = Location::factory().create().await?;
    let location_id = location.id.to_string();

    app.get(format!("/storages/create?location_id={location_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Create")
        .has_count("locations", 1)
        .equals("default_location_id", location.id.to_string());

    app.post("/storages")
        .acting_as(&user)
        .form([
            ("name", "Haier Chiller HXC-158"),
            ("location_id", location_id.as_str()),
            ("type", "chiller"),
            ("description", "Kapasitas 158 liter, rak PRC"),
        ])
        .await
        .assert_redirect_to(route!(storages::index)?);

    let created = Storage::query()
        .filter(Storage::name.eq("Haier Chiller HXC-158"))
        .first()
        .await?
        .expect("storage should exist in database");
    assert_eq!(created.location_id, location.id);
    assert_eq!(created.storage_type, StorageType::Chiller);
    assert_eq!(created.description.as_deref(), Some("Kapasitas 158 liter, rak PRC"));

    app.post("/storages")
        .acting_as(&user)
        .form([
            ("name", "Cool Box Distribusi A"),
            ("location_id", location_id.as_str()),
            ("type", "cool_box"),
            ("description", ""),
        ])
        .await
        .assert_redirect_to(route!(storages::index)?);

    let cool_box = Storage::query()
        .filter(Storage::name.eq("Cool Box Distribusi A"))
        .first()
        .await?
        .expect("cool box should exist in database");
    assert_eq!(cool_box.storage_type, StorageType::CoolBox);
    assert!(cool_box.description.is_none());

    Ok(())
}

#[laravel::test]
async fn storing_a_storage_validates_input_location_and_type(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;

    app.post("/storages")
        .from("/storages/create")
        .acting_as(&user)
        .form([
            ("name", ""),
            ("location_id", "00000000-0000-0000-0000-000000000000"),
            ("type", "invalid_type"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "location_id", "type"]);

    app.assert_database_count("storages", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_view_a_storage_detail_with_location(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let location = create!(Location {
        name: "Ruang Plasma",
        description: Some("Lantai 2 Sayap Timur".to_owned()),
    })
    .await?;
    let storage = create!(Storage {
        location: &location,
        name: "Ultra Freezer UF-01",
        description: Some("Suhu -30C".to_owned()),
        storage_type: StorageType::Freezer,
    })
    .await?;

    app.get(&route!(storages::show, &storage)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Show")
        .equals("storage.id", storage.id.to_string())
        .equals("storage.type", "freezer")
        .equals("storage.location.id", location.id.to_string())
        .equals("storage.location.name", "Ruang Plasma");

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_update_a_storage(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let first_location = Location::factory().create().await?;
    let second_location = Location::factory().create().await?;
    let storage = create!(Storage::factory() {
        location: &first_location,
        storage_type: StorageType::Chiller,
    })
    .await?;

    app.get(&route!(storages::edit, &storage)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("storages/Edit")
        .equals("storage.id", storage.id.to_string())
        .has_count("locations", 2);

    let second_id = second_location.id.to_string();

    app.put(&route!(storages::update, &storage)?)
        .from(&route!(storages::edit, &storage)?)
        .acting_as(&user)
        .form([
            ("name", "Freezer Diperbarui"),
            ("location_id", second_id.as_str()),
            ("type", "freezer"),
            ("description", "Dipindahkan ke ruang baru"),
        ])
        .await
        .assert_redirect_to(route!(storages::show, &storage)?);

    let updated = Storage::find_or_fail(storage.id).await?;
    assert_eq!(updated.name, "Freezer Diperbarui");
    assert_eq!(updated.location_id, second_location.id);
    assert_eq!(updated.storage_type, StorageType::Freezer);
    assert_eq!(updated.description.as_deref(), Some("Dipindahkan ke ruang baru"));

    Ok(())
}

#[laravel::test]
async fn users_can_delete_a_storage(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let storage = Storage::factory().minimal().create().await?;

    app.delete(&route!(storages::destroy, &storage)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(storages::index)?);

    app.assert_model_missing(&storage).await;

    Ok(())
}

#[laravel::test]
async fn policies_authorize_authenticated_users_for_storage_abilities(_app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let roleless = User::factory().create().await?;
    let storage = Storage::factory().minimal().create().await?;

    assert!(!roleless.can(StoragePolicy::view_any, ()).await?);
    assert!(!roleless.can(StoragePolicy::create, ()).await?);
    assert!(!roleless.can(StoragePolicy::view, &storage).await?);
    assert!(!roleless.can(StoragePolicy::update, &storage).await?);
    assert!(!roleless.can(StoragePolicy::delete, &storage).await?);

    assert!(user.can(StoragePolicy::view_any, ()).await?);
    assert!(user.can(StoragePolicy::create, ()).await?);
    assert!(user.can(StoragePolicy::view, &storage).await?);
    assert!(user.can(StoragePolicy::update, &storage).await?);
    assert!(user.can(StoragePolicy::delete, &storage).await?);

    Ok(())
}

#[laravel::test]
async fn storages_validate_code_uniqueness_temperature_and_calibration_ranges(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let location = Location::factory().create().await?;
    let location_id = location.id.to_string();

    app.post("/storages")
        .from("/storages/create")
        .acting_as(&user)
        .form([
            ("code", "ch-01"),
            ("name", "Chiller Utama 01"),
            ("location_id", location_id.as_str()),
            ("type", "chiller"),
            ("status", "active"),
            ("capacity", "150"),
            ("min_temp_c", "2.00"),
            ("max_temp_c", "6.00"),
            ("last_calibrated_at", "2026-06-01"),
            ("next_calibration_at", "2027-06-01"),
        ])
        .await
        .assert_redirect_to(route!(storages::index)?);

    let created = Storage::query()
        .filter(Storage::code.eq("CH-01"))
        .first()
        .await?
        .expect("storage with uppercased code should exist");
    assert_eq!(created.capacity, Some(150));
    assert_eq!(created.status, app::models::StorageStatus::Active);

    // Duplicate asset code rejected
    app.post("/storages")
        .from("/storages/create")
        .acting_as(&user)
        .form([
            ("code", "CH-01"),
            ("name", "Chiller Duplikat"),
            ("location_id", location_id.as_str()),
            ("type", "chiller"),
        ])
        .await
        .assert_redirect_back_with_errors(&["code"]);

    // Invalid temp range (min > max) and invalid calibration range (next < last) rejected
    app.post("/storages")
        .from("/storages/create")
        .acting_as(&user)
        .form([
            ("code", "CH-02"),
            ("name", "Chiller Suhu Terbalik"),
            ("location_id", location_id.as_str()),
            ("type", "chiller"),
            ("min_temp_c", "8"),
            ("max_temp_c", "4"),
            ("last_calibrated_at", "2026-12-01"),
            ("next_calibration_at", "2026-11-01"),
        ])
        .await
        .assert_redirect_back_with_errors(&["max_temp_c", "next_calibration_at"]);

    // Updating self keeps same code cleanly and updates status filter
    app.put(&route!(storages::update, &created)?)
        .from(&route!(storages::edit, &created)?)
        .acting_as(&user)
        .form([
            ("code", "CH-01"),
            ("name", "Chiller Utama 01"),
            ("location_id", location_id.as_str()),
            ("type", "chiller"),
            ("status", "maintenance"),
            ("capacity", "160"),
            ("min_temp_c", "2"),
            ("max_temp_c", "6"),
        ])
        .await
        .assert_redirect_to(route!(storages::show, &created)?);

    app.get("/storages?status=maintenance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("storages.data", 1)
        .equals("storages.data.0.id", created.id.to_string());

    Ok(())
}

#[laravel::test]
async fn referenced_storage_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let storage = Storage::factory().create().await?;
    create!(BloodUnit::factory() {
        storage: &storage,
    })
    .await?;

    app.delete(&route!(storages::destroy, &storage)?)
        .from(&route!(storages::show, &storage)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(storages::show, &storage)?);

    app.assert_model_exists(&storage).await;

    Ok(())
}
