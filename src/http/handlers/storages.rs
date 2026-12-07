use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::models::{BloodUnit, Location, Storage, StoragePolicy, StorageStatus, StorageType, User};

#[laravel::query]
#[derive(Serialize)]
pub struct StorageFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub location_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub storage_type: Option<StorageType>,
    pub status: Option<StorageStatus>,
}

#[laravel::query]
pub struct CreateStorageQuery {
    pub location_id: Option<Uuid>,
}

#[laravel::input(fills = Storage)]
pub struct StorageInput {
    #[transform(uppercase)]
    #[validate(max_length(50), regex(r"\A[A-Z0-9\-_]+\z"))]
    pub code: Option<String>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, exists(Location::id))]
    pub location_id: Uuid,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[validate(required)]
    pub storage_type: StorageType,
    #[validate(min_value(1), max_value(100000))]
    pub capacity: Option<i32>,
    #[validate(between(-100.0, 60.0))]
    pub min_temp_c: Option<Decimal>,
    #[validate(between(-100.0, 60.0))]
    pub max_temp_c: Option<Decimal>,
    #[serde(default)]
    pub status: StorageStatus,
    pub last_calibrated_at: Option<Date>,
    pub next_calibration_at: Option<Date>,
}

impl ValidatesRequest for StorageInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("storage").is_some() {
            let storage: Storage = request.model("storage").await?;
            request.authorize(StoragePolicy::update, &storage).await?;
        } else {
            request.authorize(StoragePolicy::create, ()).await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if request.route("storage").is_some() {
            let storage: Storage = request.model("storage").await?;
            return Ok(rules.field("code", [Rule::unique(Storage::code).ignore(storage.id)]));
        }

        Ok(rules.field("code", [Rule::unique(Storage::code)]))
    }
}

fn validate_storage_ranges(input: &StorageInput) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();

    if let (Some(min), Some(max)) = (&input.min_temp_c, &input.max_temp_c)
        && min > max
    {
        errors.add(
            "max_temp_c",
            "Suhu maksimum harus lebih besar atau sama dengan suhu minimum.",
        );
    }

    if let (Some(last), Some(next)) = (&input.last_calibrated_at, &input.next_calibration_at)
        && next < last
    {
        errors.add(
            "next_calibration_at",
            "Jadwal kalibrasi berikutnya tidak boleh lebih awal dari tanggal kalibrasi terakhir.",
        );
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
}

#[derive(Serialize)]
struct LocationOption {
    id: Uuid,
    name: String,
}

async fn location_options() -> laravel::Result<Vec<LocationOption>> {
    let locations = Location::query()
        .order_by(Location::name)
        .order_by(Location::id)
        .get()
        .await?;

    Ok(locations
        .into_iter()
        .map(|location| LocationOption {
            id: location.id,
            name: location.name,
        })
        .collect())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StorageFilters>,
) -> laravel::Result<Page> {
    user.authorize(StoragePolicy::view_any, ()).await?;

    let storages = Storage::query()
        .with(Storage::location)
        .filter(filters.search.as_deref().map(|search| {
            Storage::name.contains(search) | Storage::code.contains(search) | Storage::description.contains(search)
        }))
        .filter(filters.location_id.map(|id| Storage::location_id.eq(id)))
        .filter(
            filters
                .storage_type
                .map(|storage_type| Storage::storage_type.eq(storage_type)),
        )
        .filter(filters.status.map(|status| Storage::status.eq(status)))
        .order_by(Storage::created_at.desc())
        .order_by(Storage::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    let locations = location_options().await?;

    Ok(inertia::render(
        "storages/Index",
        props! { storages, filters, locations },
    ))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<CreateStorageQuery>,
) -> laravel::Result<Page> {
    user.authorize(StoragePolicy::create, ()).await?;

    let locations = location_options().await?;

    Ok(inertia::render(
        "storages/Create",
        props! {
            locations,
            default_location_id => query.location_id,
        },
    ))
}

pub async fn store(Valid(input): Valid<StorageInput>) -> laravel::Result<Redirect> {
    validate_storage_ranges(&input)?;

    let storage = create!(Storage { ..input }).await?;

    inertia::flash(
        "toast",
        format!("Data penyimpanan \"{}\" berhasil ditambahkan.", storage.name),
    )?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut storage: Storage) -> laravel::Result<Page> {
    user.authorize(StoragePolicy::view, &storage).await?;

    storage.load(Storage::location).await?;

    Ok(inertia::render("storages/Show", props! { storage }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, storage: Storage) -> laravel::Result<Page> {
    user.authorize(StoragePolicy::update, &storage).await?;

    let locations = location_options().await?;

    Ok(inertia::render("storages/Edit", props! { storage, locations }))
}

pub async fn update(mut storage: Storage, Valid(input): Valid<StorageInput>) -> laravel::Result<Redirect> {
    validate_storage_ranges(&input)?;

    update!(storage { ..input }).await?;

    inertia::flash(
        "toast",
        format!("Data penyimpanan \"{}\" berhasil diperbarui.", storage.name),
    )?;

    Ok(redirect!(show, &storage))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, storage: Storage) -> laravel::Result<Redirect> {
    user.authorize(StoragePolicy::delete, &storage).await?;

    let name = storage.name.clone();
    let blocked_count = db::transaction(async |_| {
        db::table("storages")
            .filter(col("id").eq(storage.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let count: u64 = BloodUnit::query()
            .filter(BloodUnit::storage_id.eq(storage.id))
            .count()
            .await?;
        if count > 0 {
            return Ok::<Option<u64>, laravel::Error>(Some(count));
        }

        let locked = Storage::find_or_fail(storage.id).await?;
        locked.delete().await?;
        Ok(None)
    })
    .await?;

    if let Some(count) = blocked_count {
        inertia::flash(
            "error",
            format!("Data penyimpanan \"{name}\" tidak dapat dihapus karena masih menampung {count} kantong darah."),
        )?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", format!("Data penyimpanan \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
