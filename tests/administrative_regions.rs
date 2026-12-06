use app::actions::import_regions::{import_regions, parse_kodepos_sql, parse_wilayah_sql};
use app::actions::seed_rbac::{assign_role_to_user, seed_rbac};
use app::http::handlers::sessions;
use app::models::{AdministrativeRegion, RegionLevel, Role, User};
use laravel::testing::prelude::*;

async fn super_admin_user() -> laravel::Result<User> {
    seed_rbac().await?;
    let user = User::factory().create().await?;
    assign_role_to_user(&user, Role::SUPER_ADMIN).await?;
    Ok(user)
}

const SAMPLE_WILAYAH_SQL: &str = r#"
INSERT INTO wilayah (kode, nama) VALUES
('11','Aceh'),
('11.01','Kabupaten Aceh Selatan'),
('11.01.02','Kluet Utara'),
('11.01.02.2018','Pasi Kuala Ba''u'),
('31','DKI Jakarta'),
('31.71','Kota Jakarta Pusat'),
('31.71.04','Senen'),
('31.71.04.1001','Senen');
"#;

const SAMPLE_KODEPOS_SQL: &str = r#"
INSERT INTO wilayah_kodepos(kode,kodepos) VALUES
('31.71.04.1001', '10410'),
('11.01.02.2018', '23771');
"#;

#[laravel::test]
async fn sql_dataset_parsers_normalize_codes_and_handle_quotes(_app: Application) -> laravel::Result<()> {
    let postal_codes = parse_kodepos_sql(SAMPLE_KODEPOS_SQL);
    let regions = parse_wilayah_sql(SAMPLE_WILAYAH_SQL, &postal_codes);

    assert_eq!(regions.len(), 8);

    let quoted = regions
        .iter()
        .find(|region| region.code == "1101022018")
        .expect("village with escaped quote should parse");
    assert_eq!(quoted.kemendagri_code, "11.01.02.2018");
    assert_eq!(quoted.parent_code.as_deref(), Some("110102"));
    assert_eq!(quoted.level, RegionLevel::Village);
    assert_eq!(quoted.name, "Pasi Kuala Ba'u");
    assert_eq!(quoted.postal_code.as_deref(), Some("23771"));

    let jakarta = regions
        .iter()
        .find(|region| region.code == "31")
        .expect("province should parse");
    assert_eq!(jakarta.level, RegionLevel::Province);
    assert!(jakarta.parent_code.is_none());
    assert!(jakarta.postal_code.is_none());

    Ok(())
}

#[laravel::test]
async fn import_regions_upserts_idempotently(app: Application) -> laravel::Result<()> {
    let postal_codes = parse_kodepos_sql(SAMPLE_KODEPOS_SQL);
    let regions = parse_wilayah_sql(SAMPLE_WILAYAH_SQL, &postal_codes);

    let first_summary = import_regions(regions).await?;
    assert_eq!(first_summary.total, 8);
    assert_eq!(first_summary.provinces, 2);
    assert_eq!(first_summary.cities, 2);
    assert_eq!(first_summary.districts, 2);
    assert_eq!(first_summary.villages, 2);
    assert_eq!(first_summary.with_postal_code, 2);

    let updated_sql = "('31','Daerah Khusus Jakarta'),\n('31.71','Kota Adm. Jakarta Pusat');";
    let second_summary = import_regions(parse_wilayah_sql(updated_sql, &postal_codes)).await?;
    assert_eq!(second_summary.total, 2);

    app.assert_database_count("administrative_regions", 8).await;

    let updated = AdministrativeRegion::find_or_fail("31".to_owned()).await?;
    assert_eq!(updated.name, "Daerah Khusus Jakarta");

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_from_administrative_regions_endpoint(app: Application) -> laravel::Result<()> {
    app.get("/administrative-regions")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_query_provinces_children_and_search(app: Application) -> laravel::Result<()> {
    let user = super_admin_user().await?;
    let postal_codes = parse_kodepos_sql(SAMPLE_KODEPOS_SQL);
    import_regions(parse_wilayah_sql(SAMPLE_WILAYAH_SQL, &postal_codes)).await?;

    let provinces = app
        .get("/administrative-regions")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    let provinces = provinces.as_array().expect("provinces should be JSON array");
    assert_eq!(provinces.len(), 2);
    assert_eq!(provinces[0]["code"], "11");
    assert!(provinces[0].get("created_at").is_none());
    assert!(provinces[0].get("updated_at").is_none());
    assert_eq!(provinces[1]["code"], "31");

    let fallback = app
        .get("/administrative-regions?parent_code=abc")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    let fallback = fallback.as_array().expect("fallback response should be JSON array");
    assert_eq!(fallback.len(), 2);
    assert_eq!(fallback[0]["code"], "11");

    let cities = app
        .get("/administrative-regions?parent_code=31")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    let cities = cities.as_array().expect("cities should be JSON array");
    assert_eq!(cities.len(), 1);
    assert_eq!(cities[0]["code"], "3171");

    let villages = app
        .get("/administrative-regions?parent_code=317104&search=Senen")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    let villages = villages.as_array().expect("villages should be JSON array");
    assert_eq!(villages.len(), 1);
    assert_eq!(villages[0]["code"], "3171041001");
    assert_eq!(villages[0]["postal_code"], "10410");

    Ok(())
}
