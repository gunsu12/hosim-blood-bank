use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::models::{AdministrativeRegion, HierarchyError, Supplier, SupplierPolicy, User, ValidatedRegionHierarchy};

#[laravel::query]
#[derive(Serialize)]
pub struct SupplierFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Supplier)]
pub struct SupplierInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[fill(skip)]
    #[validate(required, digits(2))]
    pub province_code: String,
    #[fill(skip)]
    #[validate(required, digits(4))]
    pub city_code: String,
    #[fill(skip)]
    #[validate(required, digits(6))]
    pub district_code: String,
    #[fill(skip)]
    #[validate(required, digits(10))]
    pub village_code: String,
    #[fill(skip)]
    #[validate(digits(5))]
    pub postal_code: Option<String>,
    #[fill(skip)]
    #[validate(digits_between(1, 3))]
    pub rt: Option<String>,
    #[fill(skip)]
    #[validate(digits_between(1, 3))]
    pub rw: Option<String>,
    #[validate(max_length(30), regex(r"\A[0-9+\-\s()]{5,30}\z"))]
    pub call_center: Option<String>,
    #[validate(max_length(30), regex(r"\A[0-9+\-\s()]{5,30}\z"))]
    pub whatsapp: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(url, max_length(255))]
    pub website: Option<String>,
    #[validate(max_length(20), regex(r"\A-?\d{1,2}(\.\d{1,8})?\z"))]
    pub latitude: Option<String>,
    #[validate(max_length(20), regex(r"\A-?\d{1,3}(\.\d{1,8})?\z"))]
    pub longitude: Option<String>,
    #[validate(required, max_length(1000))]
    pub addresses: String,
    #[validate(max_length(255))]
    pub contact_person: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[fill(skip)]
    #[validate(required_if_accepted(is_active), max_length(100))]
    pub pks_number: Option<String>,
}

impl ValidatesRequest for SupplierInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("supplier").is_some() {
            let supplier: Supplier = request.model("supplier").await?;
            request.authorize(SupplierPolicy::update, &supplier).await?;
        } else {
            request.authorize(SupplierPolicy::create, ()).await?;
        }

        Ok(true)
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SupplierFilters>,
) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::view_any, ()).await?;
    let suppliers = Supplier::query()
        .filter(filters.search.as_deref().map(|search| {
            Supplier::name.contains(search)
                | Supplier::location.contains(search)
                | Supplier::addresses.contains(search)
                | Supplier::contact_person.contains(search)
                | Supplier::village_code.starts_with(search)
                | Supplier::pks_number.contains(search)
        }))
        .order_by(Supplier::created_at.desc())
        .order_by(Supplier::uuid.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("suppliers/Index", props! { suppliers, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::create, ()).await?;

    let provinces = AdministrativeRegion::provinces().await?;

    Ok(inertia::render("suppliers/Create", props! { provinces }))
}

pub async fn store(Valid(input): Valid<SupplierInput>) -> laravel::Result<Redirect> {
    validate_coordinates(input.latitude.as_deref(), input.longitude.as_deref())?;

    let supplier = db::transaction(async |_| {
        let hierarchy = validate_supplier_region(&input).await?;
        let location = hierarchy.location_summary();
        let postal_code = input.postal_code.clone().or(hierarchy.village.postal_code);
        let rt = pad_rt_rw(input.rt.as_deref());
        let rw = pad_rt_rw(input.rw.as_deref());
        let pks_number = input.is_active.then(|| input.pks_number.clone()).flatten();
        let province_code = input.province_code.clone();
        let city_code = input.city_code.clone();
        let district_code = input.district_code.clone();
        let village_code = input.village_code.clone();

        create!(Supplier {
            location,
            province_code,
            city_code,
            district_code,
            village_code,
            postal_code,
            rt,
            rw,
            pks_number,
            ..input
        })
        .await
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Data asal darah \"{}\" berhasil ditambahkan.", supplier.name),
    )?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, supplier: Supplier) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::view, &supplier).await?;

    let region = AdministrativeRegion::resolve_optional(
        supplier.province_code.as_deref(),
        supplier.city_code.as_deref(),
        supplier.district_code.as_deref(),
        supplier.village_code.as_deref(),
    )
    .await?;

    Ok(inertia::render("suppliers/Show", props! { supplier, region }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, supplier: Supplier) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::update, &supplier).await?;

    let provinces = AdministrativeRegion::provinces().await?;
    let cities = match supplier.province_code.as_deref() {
        Some(code) => AdministrativeRegion::children_of(code).await?,
        None => Vec::new(),
    };
    let districts = match supplier.city_code.as_deref() {
        Some(code) => AdministrativeRegion::children_of(code).await?,
        None => Vec::new(),
    };
    let villages = match supplier.district_code.as_deref() {
        Some(code) => AdministrativeRegion::children_of(code).await?,
        None => Vec::new(),
    };

    Ok(inertia::render(
        "suppliers/Edit",
        props! { supplier, provinces, cities, districts, villages },
    ))
}

pub async fn update(mut supplier: Supplier, Valid(input): Valid<SupplierInput>) -> laravel::Result<Redirect> {
    validate_coordinates(input.latitude.as_deref(), input.longitude.as_deref())?;

    db::transaction(async |_| {
        let hierarchy = validate_supplier_region(&input).await?;
        let location = hierarchy.location_summary();
        let postal_code = input.postal_code.clone().or(hierarchy.village.postal_code);
        let rt = pad_rt_rw(input.rt.as_deref());
        let rw = pad_rt_rw(input.rw.as_deref());
        let pks_number = input.is_active.then(|| input.pks_number.clone()).flatten();
        let province_code = input.province_code.clone();
        let city_code = input.city_code.clone();
        let district_code = input.district_code.clone();
        let village_code = input.village_code.clone();

        update!(supplier {
            location,
            province_code,
            city_code,
            district_code,
            village_code,
            postal_code,
            rt,
            rw,
            pks_number,
            ..input
        })
        .await?;

        Ok::<(), laravel::Error>(())
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Data asal darah \"{}\" berhasil diperbarui.", supplier.name),
    )?;

    Ok(redirect!(show, &supplier))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, supplier: Supplier) -> laravel::Result<Redirect> {
    user.authorize(SupplierPolicy::delete, &supplier).await?;

    let name = supplier.name.clone();

    supplier.delete().await?;

    inertia::flash("toast", format!("Data asal darah \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}

async fn validate_supplier_region(input: &SupplierInput) -> laravel::Result<ValidatedRegionHierarchy> {
    match AdministrativeRegion::validate_hierarchy(
        &input.province_code,
        &input.city_code,
        &input.district_code,
        &input.village_code,
    )
    .await?
    {
        Ok(hierarchy) => Ok(hierarchy),
        Err(HierarchyError::InvalidProvince) => invalid!(province_code => "Kode provinsi tidak valid."),
        Err(HierarchyError::InvalidCity) => invalid!(
            city_code => "Kabupaten/kota tidak sesuai dengan provinsi yang dipilih."
        ),
        Err(HierarchyError::InvalidDistrict) => invalid!(
            district_code => "Kecamatan tidak sesuai dengan kabupaten/kota yang dipilih."
        ),
        Err(HierarchyError::InvalidVillage) => invalid!(
            village_code => "Kelurahan/desa tidak sesuai dengan kecamatan yang dipilih."
        ),
    }
}

fn validate_coordinates(latitude: Option<&str>, longitude: Option<&str>) -> laravel::Result<()> {
    if let Some(lat) = latitude {
        let value = lat.parse::<f64>().ok();
        if value.is_none_or(|n| !(-90.0..=90.0).contains(&n)) {
            invalid!(latitude => "Latitude harus berada di antara -90 dan 90.");
        }
    }

    if let Some(lng) = longitude {
        let value = lng.parse::<f64>().ok();
        if value.is_none_or(|n| !(-180.0..=180.0).contains(&n)) {
            invalid!(longitude => "Longitude harus berada di antara -180 dan 180.");
        }
    }

    Ok(())
}

fn pad_rt_rw(value: Option<&str>) -> Option<String> {
    value.map(|digits| format!("{digits:0>3}"))
}
