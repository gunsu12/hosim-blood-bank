use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::models::{Location, Storage, StoragePolicy, StorageType, User};

#[laravel::query]
#[derive(Serialize)]
pub struct StorageFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub location_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub storage_type: Option<StorageType>,
}

#[laravel::query]
pub struct CreateStorageQuery {
    pub location_id: Option<Uuid>,
}

#[laravel::input(fills = Storage)]
pub struct StorageInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, exists(Location::id))]
    pub location_id: Uuid,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[validate(required)]
    pub storage_type: StorageType,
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
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| Storage::name.contains(search) | Storage::description.contains(search)),
        )
        .filter(filters.location_id.map(|id| Storage::location_id.eq(id)))
        .filter(
            filters
                .storage_type
                .map(|storage_type| Storage::storage_type.eq(storage_type)),
        )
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

    storage.delete().await?;

    inertia::flash("toast", format!("Data penyimpanan \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
