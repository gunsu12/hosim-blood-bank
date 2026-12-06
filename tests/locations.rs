use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{locations, sessions};
use app::models::{Location, LocationPolicy, Permission, Role, Storage, StorageType, User};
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
async fn guests_are_redirected_from_location_routes(app: Application) -> laravel::Result<()> {
    let location = Location::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/locations").await.assert_redirect_to(&login_url);
    app.get("/locations/create").await.assert_redirect_to(&login_url);
    app.post("/locations")
        .form([("name", "Ruang Bank Darah")])
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(locations::show, &location)?)
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(locations::edit, &location)?)
        .await
        .assert_redirect_to(&login_url);
    app.put(&route!(locations::update, &location)?)
        .form([("name", "Ruang Baru")])
        .await
        .assert_redirect_to(&login_url);
    app.delete(&route!(locations::destroy, &location)?)
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn users_can_list_and_search_locations_with_storage_counts(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let utama = create!(Location {
        name: "Ruang Utama Lt. 1",
        description: Some("Area penyimpanan darah komponen".to_owned()),
    })
    .await?;
    let igd = create!(Location {
        name: "Depo IGD",
        description: Some("Penyimpanan cepat unit gawat darurat".to_owned()),
    })
    .await?;

    create!(Storage {
        location: &utama,
        name: "Chiller A1",
        description: None::<String>,
        storage_type: StorageType::Chiller,
    })
    .await?;
    create!(Storage {
        location: &utama,
        name: "Freezer F1",
        description: None::<String>,
        storage_type: StorageType::Freezer,
    })
    .await?;

    app.get("/locations")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Index")
        .has_count("locations.data", 2)
        .equals("locations.data.0.id", igd.id.to_string())
        .equals("locations.data.0.storages_count", 0)
        .equals("locations.data.1.id", utama.id.to_string())
        .equals("locations.data.1.storages_count", 2);

    app.get("/locations?search=komponen")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Index")
        .has_count("locations.data", 1)
        .equals("locations.data.0.id", utama.id.to_string())
        .equals("filters.search", "komponen");

    Ok(())
}

#[laravel::test]
async fn users_can_view_create_and_store_a_location(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;

    app.get("/locations/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Create");

    app.post("/locations")
        .acting_as(&user)
        .form([
            ("name", "Ruang Karantina Darah"),
            ("description", "Digunakan sebelum hasil uji saring terbit."),
        ])
        .await
        .assert_redirect_to(route!(locations::index)?);

    let created = Location::query()
        .filter(Location::name.eq("Ruang Karantina Darah"))
        .first()
        .await?
        .expect("location should exist in database");
    assert_eq!(
        created.description.as_deref(),
        Some("Digunakan sebelum hasil uji saring terbit.")
    );

    app.post("/locations")
        .acting_as(&user)
        .form([("name", "Ruang Tanpa Deskripsi"), ("description", "")])
        .await
        .assert_redirect_to(route!(locations::index)?);

    let minimal = Location::query()
        .filter(Location::name.eq("Ruang Tanpa Deskripsi"))
        .first()
        .await?
        .expect("minimal location should exist in database");
    assert!(minimal.description.is_none());

    Ok(())
}

#[laravel::test]
async fn storing_a_location_validates_input(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;

    app.post("/locations")
        .from("/locations/create")
        .acting_as(&user)
        .form([("name", ""), ("description", "Deskripsi tanpa nama")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_count("locations", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_view_a_location_detail_with_storages(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let location = create!(Location {
        name: "Ruang Crossmatch",
        description: Some("Dekat laboratorium uji silang".to_owned()),
    })
    .await?;
    let storage = create!(Storage {
        location: &location,
        name: "Platelet Incubator 01",
        description: None::<String>,
        storage_type: StorageType::PlateletAgitator,
    })
    .await?;

    app.get(&route!(locations::show, &location)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Show")
        .equals("location.id", location.id.to_string())
        .equals("location.name", "Ruang Crossmatch")
        .has_count("location.storages", 1)
        .equals("location.storages.0.id", storage.id.to_string())
        .equals("location.storages.0.type", "platelet_agitator");

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_update_a_location(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let location = Location::factory().create().await?;

    app.get(&route!(locations::edit, &location)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Edit")
        .equals("location.id", location.id.to_string());

    app.put(&route!(locations::update, &location)?)
        .from(&route!(locations::edit, &location)?)
        .acting_as(&user)
        .form([
            ("name", "Ruang Bank Darah Terpadu"),
            ("description", "Gedung A Lantai 2"),
        ])
        .await
        .assert_redirect_to(route!(locations::show, &location)?);

    let updated = Location::find_or_fail(location.id).await?;
    assert_eq!(updated.name, "Ruang Bank Darah Terpadu");
    assert_eq!(updated.description.as_deref(), Some("Gedung A Lantai 2"));

    Ok(())
}

#[laravel::test]
async fn deleting_a_location_respects_linked_storages(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let in_use = Location::factory().create().await?;
    create!(Storage::factory() { location: &in_use }).await?;
    let unused = Location::factory().create().await?;

    app.delete(&route!(locations::destroy, &in_use)?)
        .from(&route!(locations::show, &in_use)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(locations::show, &in_use)?);

    app.assert_model_exists(&in_use).await;

    app.delete(&route!(locations::destroy, &unused)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(locations::index)?);

    app.assert_model_missing(&unused).await;

    Ok(())
}

#[laravel::test]
async fn policies_authorize_authenticated_users_for_location_abilities(_app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let roleless = User::factory().create().await?;
    let location = Location::factory().minimal().create().await?;

    assert!(!roleless.can(LocationPolicy::view_any, ()).await?);
    assert!(!roleless.can(LocationPolicy::create, ()).await?);
    assert!(!roleless.can(LocationPolicy::view, &location).await?);
    assert!(!roleless.can(LocationPolicy::update, &location).await?);
    assert!(!roleless.can(LocationPolicy::delete, &location).await?);

    assert!(user.can(LocationPolicy::view_any, ()).await?);
    assert!(user.can(LocationPolicy::create, ()).await?);
    assert!(user.can(LocationPolicy::view, &location).await?);
    assert!(user.can(LocationPolicy::update, &location).await?);
    assert!(user.can(LocationPolicy::delete, &location).await?);

    Ok(())
}

#[laravel::test]
async fn location_show_omits_storages_when_user_lacks_storages_view(app: Application) -> laravel::Result<()> {
    seed_rbac().await?;

    let locations_only_role = create!(Role {
        name: "Locations Only",
        slug: "locations_only",
        description: None::<String>,
        is_system: false,
    })
    .await?;
    let locations_view = Permission::query()
        .filter(Permission::slug.eq("locations.view"))
        .first_or_fail()
        .await?;
    locations_only_role.permissions().attach(&locations_view).await?;

    let actor = User::factory().create().await?;
    actor.roles().attach(&locations_only_role).await?;

    let location = Location::factory().create().await?;
    create!(Storage::factory() { location: &location }).await?;

    app.get(&route!(locations::show, &location)?)
        .acting_as(&actor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("locations/Show")
        .missing("location.storages");

    Ok(())
}
