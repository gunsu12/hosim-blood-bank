use app::actions::import_regions::{import_regions, parse_kodepos_sql, parse_wilayah_sql};
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::{sessions, suppliers};
use app::models::{AdministrativeRegionPolicy, BloodUnit, Role, Supplier, SupplierPolicy, User};
use laravel::auth::Authorizable;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn super_admin_user() -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, Role::SUPER_ADMIN).await?;
    Ok(user)
}

const SAMPLE_REGIONS_SQL: &str = r#"
('31','DKI Jakarta'),
('31.71','Kota Jakarta Pusat'),
('31.71.04','Senen'),
('31.71.04.1001','Senen'),
('32','Jawa Barat'),
('32.73','Kota Bandung'),
('32.73.01','Sukasari'),
('32.73.01.1001','Sukarasa');
"#;

const SAMPLE_KODEPOS_SQL: &str = r#"
('31.71.04.1001','10410'),
('32.73.01.1001','40152');
"#;

async fn seed_sample_regions() -> laravel::Result<()> {
    let postal_codes = parse_kodepos_sql(SAMPLE_KODEPOS_SQL);
    let regions = parse_wilayah_sql(SAMPLE_REGIONS_SQL, &postal_codes);
    import_regions(regions).await?;

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_from_supplier_routes(app: Application) -> laravel::Result<()> {
    let supplier = Supplier::factory().create().await?;
    let login_url = route!(sessions::create)?;

    app.get("/suppliers").await.assert_redirect_to(&login_url);
    app.get("/suppliers/create").await.assert_redirect_to(&login_url);
    app.post("/suppliers")
        .form([
            ("name", "UTD PMI"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Kramat Raya"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(suppliers::show, &supplier)?)
        .await
        .assert_redirect_to(&login_url);
    app.get(&route!(suppliers::edit, &supplier)?)
        .await
        .assert_redirect_to(&login_url);
    app.put(&route!(suppliers::update, &supplier)?)
        .form([
            ("name", "UTD PMI Baru"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Kramat Raya"),
        ])
        .await
        .assert_redirect_to(&login_url);
    app.delete(&route!(suppliers::destroy, &supplier)?)
        .await
        .assert_redirect_to(&login_url);

    Ok(())
}

#[laravel::test]
async fn users_can_list_and_search_suppliers(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let jakarta = create!(Supplier::factory() {
        name: "UTD PMI Jakarta Pusat",
        location: "Senen, Senen, Kota Jakarta Pusat, DKI Jakarta",
        village_code: Some("3171041001".to_owned()),
        addresses: "Jl. Kramat Raya No. 47",
        pks_number: Some("001/PKS-JKT/2026".to_owned()),
    })
    .await?;
    let bandung = create!(Supplier::factory() {
        name: "UTD PMI Kota Bandung",
        location: "Sukarasa, Sukasari, Kota Bandung, Jawa Barat",
        village_code: Some("3273011001".to_owned()),
        addresses: "Jl. Aceh No. 79",
        pks_number: Some("002/PKS-BDG/2026".to_owned()),
    })
    .await?;

    app.get("/suppliers")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Index")
        .has("suppliers.data")
        .has_count("suppliers.data", 2);

    app.get("/suppliers?search=Bandung")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Index")
        .has_count("suppliers.data", 1)
        .equals("suppliers.data.0.uuid", bandung.uuid.to_string())
        .equals("filters.search", "Bandung");

    app.get("/suppliers?search=317104")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Index")
        .has_count("suppliers.data", 1)
        .equals("suppliers.data.0.uuid", jakarta.uuid.to_string());

    app.get("/suppliers?search=PKS-BDG")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Index")
        .has_count("suppliers.data", 1)
        .equals("suppliers.data.0.uuid", bandung.uuid.to_string());

    Ok(())
}

#[laravel::test]
async fn users_can_view_create_and_store_a_supplier(app: Application) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;

    app.get("/suppliers/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Create")
        .has_count("provinces", 2);

    app.post("/suppliers")
        .acting_as(&user)
        .form([
            ("name", "UTD PMI Jakarta"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("postal_code", "10410"),
            ("rt", "1"),
            ("rw", "4"),
            ("call_center", "021-3906666"),
            ("whatsapp", "081234567890"),
            ("email", "Info@PMI-Jakarta.or.id"),
            ("website", "https://pmi-jakarta.or.id"),
            ("latitude", "-6.186486"),
            ("longitude", "106.845599"),
            ("addresses", "Jl. Kramat Raya No. 47"),
            ("contact_person", "Dr. Budi Santoso"),
            ("is_active", "true"),
            ("pks_number", "001/PKS/BDRS-PMI/2026"),
        ])
        .await
        .assert_redirect_to(route!(suppliers::index)?);

    app.assert_database_has(
        "suppliers",
        json!({
            "name": "UTD PMI Jakarta",
            "location": "Senen, Senen, Kota Jakarta Pusat, DKI Jakarta",
            "province_code": "31",
            "city_code": "3171",
            "district_code": "317104",
            "village_code": "3171041001",
            "postal_code": "10410",
            "rt": "001",
            "rw": "004",
            "call_center": "021-3906666",
            "whatsapp": "081234567890",
            "email": "info@pmi-jakarta.or.id",
            "website": "https://pmi-jakarta.or.id",
            "latitude": "-6.186486",
            "longitude": "106.845599",
            "addresses": "Jl. Kramat Raya No. 47",
            "contact_person": "Dr. Budi Santoso",
            "is_active": true,
            "pks_number": "001/PKS/BDRS-PMI/2026",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn users_can_store_a_supplier_with_only_required_fields(app: Application) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;

    app.post("/suppliers")
        .acting_as(&user)
        .form([
            ("name", "BDRS RSUD Tarakan"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("postal_code", ""),
            ("rt", ""),
            ("rw", ""),
            ("addresses", "Jl. Kyai Caringin No. 7"),
            ("call_center", ""),
            ("whatsapp", ""),
            ("email", ""),
            ("website", ""),
            ("latitude", ""),
            ("longitude", ""),
            ("contact_person", ""),
            ("is_active", "false"),
            ("pks_number", ""),
        ])
        .await
        .assert_redirect_to(route!(suppliers::index)?);

    let created = Supplier::first_where(Supplier::name.eq("BDRS RSUD Tarakan"))
        .await?
        .expect("supplier should be created");

    assert_eq!(created.location, "Senen, Senen, Kota Jakarta Pusat, DKI Jakarta");
    assert_eq!(created.province_code.as_deref(), Some("31"));
    assert_eq!(created.city_code.as_deref(), Some("3171"));
    assert_eq!(created.district_code.as_deref(), Some("317104"));
    assert_eq!(created.village_code.as_deref(), Some("3171041001"));
    assert_eq!(created.postal_code.as_deref(), Some("10410"));
    assert!(created.rt.is_none());
    assert!(created.rw.is_none());
    assert_eq!(created.addresses, "Jl. Kyai Caringin No. 7");
    assert!(created.call_center.is_none());
    assert!(created.whatsapp.is_none());
    assert!(created.email.is_none());
    assert!(created.website.is_none());
    assert!(created.latitude.is_none());
    assert!(created.longitude.is_none());
    assert!(created.contact_person.is_none());
    assert!(!created.is_active);
    assert!(created.pks_number.is_none());

    Ok(())
}

#[laravel::test]
async fn storing_a_supplier_validates_input_and_region_hierarchy(app: Application) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", ""),
            ("province_code", ""),
            ("city_code", ""),
            ("district_code", ""),
            ("village_code", ""),
            ("addresses", ""),
            ("email", "bukan-email"),
            ("website", "bukan-url"),
            ("is_active", "true"),
            ("pks_number", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&[
            "name",
            "province_code",
            "city_code",
            "district_code",
            "village_code",
            "addresses",
            "email",
            "website",
            "pks_number",
        ]);

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Aktif Tanpa PKS"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Contoh"),
            ("is_active", "true"),
            ("pks_number", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&["pks_number"]);

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Salah Wilayah"),
            ("province_code", "31"),
            ("city_code", "3273"),
            ("district_code", "327301"),
            ("village_code", "3273011001"),
            ("addresses", "Jl. Contoh"),
            ("is_active", "false"),
        ])
        .await
        .assert_redirect_back_with_errors(&["city_code"]);

    app.assert_database_count("suppliers", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_view_a_supplier_detail(app: Application) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;
    let supplier = create!(Supplier::factory() {
        province_code: Some("31".to_owned()),
        city_code: Some("3171".to_owned()),
        district_code: Some("317104".to_owned()),
        village_code: Some("3171041001".to_owned()),
        postal_code: Some("10410".to_owned()),
    })
    .await?;

    app.get(&route!(suppliers::show, &supplier)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Show")
        .equals("supplier.uuid", supplier.uuid.to_string())
        .equals("supplier.name", &supplier.name)
        .equals("region.province.code", "31")
        .equals("region.village.code", "3171041001");

    app.get("/suppliers/00000000-0000-0000-0000-000000000000")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_update_a_supplier(app: Application) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;
    let supplier = create!(Supplier::factory() {
        province_code: Some("31".to_owned()),
        city_code: Some("3171".to_owned()),
        district_code: Some("317104".to_owned()),
        village_code: Some("3171041001".to_owned()),
    })
    .await?;

    app.get(&route!(suppliers::edit, &supplier)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("suppliers/Edit")
        .equals("supplier.uuid", supplier.uuid.to_string())
        .has_count("provinces", 2)
        .has_count("cities", 1)
        .has_count("districts", 1)
        .has_count("villages", 1);

    app.put(&route!(suppliers::update, &supplier)?)
        .acting_as(&user)
        .form([
            ("name", "UTD PMI Diperbarui"),
            ("province_code", "32"),
            ("city_code", "3273"),
            ("district_code", "327301"),
            ("village_code", "3273011001"),
            ("postal_code", "40152"),
            ("rt", "02"),
            ("rw", "11"),
            ("addresses", "Jl. Embong Ploso No. 7-15"),
            ("call_center", "031-5313289"),
            ("whatsapp", ""),
            ("email", "Bandung@PMI.or.id"),
            ("website", "https://pmibandung.or.id"),
            ("latitude", "-6.914744"),
            ("longitude", "107.609810"),
            ("contact_person", "Siti Aminah"),
            ("is_active", "false"),
            ("pks_number", "999/OLD/2026"),
        ])
        .await
        .assert_redirect_to(route!(suppliers::show, &supplier)?);

    let updated = Supplier::find_or_fail(supplier.uuid).await?;
    assert_eq!(updated.name, "UTD PMI Diperbarui");
    assert_eq!(updated.location, "Sukarasa, Sukasari, Kota Bandung, Jawa Barat");
    assert_eq!(updated.province_code.as_deref(), Some("32"));
    assert_eq!(updated.city_code.as_deref(), Some("3273"));
    assert_eq!(updated.district_code.as_deref(), Some("327301"));
    assert_eq!(updated.village_code.as_deref(), Some("3273011001"));
    assert_eq!(updated.postal_code.as_deref(), Some("40152"));
    assert_eq!(updated.rt.as_deref(), Some("002"));
    assert_eq!(updated.rw.as_deref(), Some("011"));
    assert_eq!(updated.addresses, "Jl. Embong Ploso No. 7-15");
    assert_eq!(updated.call_center.as_deref(), Some("031-5313289"));
    assert!(updated.whatsapp.is_none());
    assert_eq!(updated.email.as_deref(), Some("bandung@pmi.or.id"));
    assert_eq!(updated.website.as_deref(), Some("https://pmibandung.or.id"));
    assert_eq!(updated.latitude.as_deref(), Some("-6.914744"));
    assert_eq!(updated.longitude.as_deref(), Some("107.609810"));
    assert_eq!(updated.contact_person.as_deref(), Some("Siti Aminah"));
    assert!(!updated.is_active);
    assert!(updated.pks_number.is_none());

    Ok(())
}

#[laravel::test]
async fn users_can_delete_a_supplier(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let supplier = Supplier::factory().minimal().create().await?;

    app.delete(&route!(suppliers::destroy, &supplier)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(suppliers::index)?);

    app.assert_model_missing(&supplier).await;

    Ok(())
}

#[laravel::test]
async fn storing_a_supplier_rejects_malformed_contacts_and_out_of_range_coordinates(
    app: Application,
) -> laravel::Result<()> {
    seed_sample_regions().await?;
    let user = super_admin_user().await?;

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Invalid Kontak & Koordinat"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Contoh"),
            ("call_center", "<script>alert(1)</script>"),
            ("whatsapp", "abc"),
            ("latitude", "-6.175392"),
            ("longitude", "106.827153"),
            ("is_active", "false"),
        ])
        .await
        .assert_redirect_back_with_errors(&["call_center", "whatsapp"]);

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Invalid Latitude"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Contoh"),
            ("latitude", "95.0"),
            ("longitude", "106.827153"),
            ("is_active", "false"),
        ])
        .await
        .assert_redirect_back_with_errors(&["latitude"]);

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Invalid Longitude"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Contoh"),
            ("latitude", "-6.175392"),
            ("longitude", "200.0"),
            ("is_active", "false"),
        ])
        .await
        .assert_redirect_back_with_errors(&["longitude"]);

    app.assert_database_count("suppliers", 0).await;

    Ok(())
}

#[laravel::test]
async fn policies_authorize_authenticated_users_for_supplier_and_region_abilities(
    _app: Application,
) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let roleless = User::factory().create().await?;
    let supplier = Supplier::factory().minimal().create().await?;

    assert!(!roleless.can(AdministrativeRegionPolicy::view_any, ()).await?);
    assert!(!roleless.can(SupplierPolicy::view_any, ()).await?);
    assert!(!roleless.can(SupplierPolicy::create, ()).await?);
    assert!(!roleless.can(SupplierPolicy::view, &supplier).await?);
    assert!(!roleless.can(SupplierPolicy::update, &supplier).await?);
    assert!(!roleless.can(SupplierPolicy::delete, &supplier).await?);

    assert!(user.can(AdministrativeRegionPolicy::view_any, ()).await?);
    assert!(user.can(SupplierPolicy::view_any, ()).await?);
    assert!(user.can(SupplierPolicy::create, ()).await?);
    assert!(user.can(SupplierPolicy::view, &supplier).await?);
    assert!(user.can(SupplierPolicy::update, &supplier).await?);
    assert!(user.can(SupplierPolicy::delete, &supplier).await?);

    Ok(())
}

#[laravel::test]
async fn suppliers_store_pks_return_policy_facility_code_and_enforce_uniqueness(
    app: Application,
) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    seed_sample_regions().await?;

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD PMI DKI Jakarta"),
            ("facility_code", "w3601"),
            ("supplier_type", "utd_pmi"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Kramat Raya No. 47"),
            ("is_active", "true"),
            ("pks_number", "001/PKS-DKI/2026"),
            ("pks_valid_until", "2027-12-31"),
            ("default_retention_days", "7"),
            ("default_return_before_expiry_days", "10"),
            ("return_policy_notes", "Retur maksimal 7 hari dengan bukti log suhu."),
        ])
        .await
        .assert_redirect_to(route!(suppliers::index)?);

    let created = Supplier::query()
        .filter(Supplier::facility_code.eq("W3601"))
        .first()
        .await?
        .expect("supplier should exist with uppercased facility_code");
    assert_eq!(created.default_retention_days, Some(7));
    assert_eq!(created.default_return_before_expiry_days, Some(10));
    assert_eq!(
        created.pks_valid_until.map(|d| d.to_string()).as_deref(),
        Some("2027-12-31")
    );
    assert_eq!(
        created.return_policy_notes.as_deref(),
        Some("Retur maksimal 7 hari dengan bukti log suhu.")
    );

    app.post("/suppliers")
        .from("/suppliers/create")
        .acting_as(&user)
        .form([
            ("name", "UTD Duplikat FIN"),
            ("facility_code", "W3601"),
            ("supplier_type", "utd_pmi"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Contoh"),
            ("is_active", "false"),
        ])
        .await
        .assert_redirect_back_with_errors(&["facility_code"]);

    // Updating the same supplier while keeping its facility_code and switching inactive clears PKS validity.
    app.put(&route!(suppliers::update, &created)?)
        .from(&route!(suppliers::edit, &created)?)
        .acting_as(&user)
        .form([
            ("name", "UTD PMI DKI Jakarta"),
            ("facility_code", "W3601"),
            ("supplier_type", "utd_rs"),
            ("province_code", "31"),
            ("city_code", "3171"),
            ("district_code", "317104"),
            ("village_code", "3171041001"),
            ("addresses", "Jl. Kramat Raya No. 47"),
            ("is_active", "false"),
            ("pks_number", "SHOULD_CLEAR"),
            ("pks_valid_until", "2027-12-31"),
        ])
        .await
        .assert_redirect_to(route!(suppliers::show, &created)?);

    let updated = Supplier::find_or_fail(created.uuid).await?;
    assert!(!updated.is_active);
    assert!(updated.pks_number.is_none());
    assert!(updated.pks_valid_until.is_none());

    // Multiple suppliers without facility_code should succeed cleanly.
    for idx in 1..=2 {
        app.post("/suppliers")
            .acting_as(&user)
            .form([
                ("name", format!("BDRS Mitra {idx}").as_str()),
                ("facility_code", ""),
                ("supplier_type", "bdrs_partner"),
                ("province_code", "31"),
                ("city_code", "3171"),
                ("district_code", "317104"),
                ("village_code", "3171041001"),
                ("addresses", "Jl. Mitra"),
                ("is_active", "false"),
            ])
            .await
            .assert_redirect_to(route!(suppliers::index)?);
    }

    app.get("/suppliers?supplier_type=bdrs_partner")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("suppliers.data", 2);

    Ok(())
}

#[laravel::test]
async fn referenced_supplier_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let supplier = Supplier::factory().minimal().create().await?;
    create!(BloodUnit::factory() {
        supplier: &supplier,
    })
    .await?;

    app.delete(&route!(suppliers::destroy, &supplier)?)
        .from(&route!(suppliers::show, &supplier)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(suppliers::show, &supplier)?);

    app.assert_model_exists(&supplier).await;

    Ok(())
}
