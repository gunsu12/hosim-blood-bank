use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::models::{Location, LocationPolicy, Storage, User};

#[laravel::query]
#[derive(Serialize)]
pub struct LocationFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Location)]
pub struct LocationInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

impl ValidatesRequest for LocationInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("location").is_some() {
            let location: Location = request.model("location").await?;
            request.authorize(LocationPolicy::update, &location).await?;
        } else {
            request.authorize(LocationPolicy::create, ()).await?;
        }

        Ok(true)
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LocationFilters>,
) -> laravel::Result<Page> {
    user.authorize(LocationPolicy::view_any, ()).await?;

    let locations = Location::query()
        .with_count(Location::storages)
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| Location::name.contains(search) | Location::description.contains(search)),
        )
        .order_by(Location::name)
        .order_by(Location::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("locations/Index", props! { locations, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(LocationPolicy::create, ()).await?;

    Ok(inertia::render("locations/Create", props! {}))
}

pub async fn store(Valid(input): Valid<LocationInput>) -> laravel::Result<Redirect> {
    let location = create!(Location { ..input }).await?;

    inertia::flash(
        "toast",
        format!("Data lokasi \"{}\" berhasil ditambahkan.", location.name),
    )?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut location: Location) -> laravel::Result<Page> {
    user.authorize(LocationPolicy::view, &location).await?;

    if user.has_permission("storages.view").await? {
        location
            .load(Location::storages.query(|query| query.order_by(Storage::name).order_by(Storage::id.desc())))
            .await?;
    }

    Ok(inertia::render("locations/Show", props! { location }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, location: Location) -> laravel::Result<Page> {
    user.authorize(LocationPolicy::update, &location).await?;

    Ok(inertia::render("locations/Edit", props! { location }))
}

pub async fn update(mut location: Location, Valid(input): Valid<LocationInput>) -> laravel::Result<Redirect> {
    update!(location { ..input }).await?;

    inertia::flash(
        "toast",
        format!("Data lokasi \"{}\" berhasil diperbarui.", location.name),
    )?;

    Ok(redirect!(show, &location))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, location: Location) -> laravel::Result<Redirect> {
    user.authorize(LocationPolicy::delete, &location).await?;

    let name = location.name.clone();

    let blocked_count = db::transaction(async |_| {
        let count: u64 = location.storages().count().await?;
        if count > 0 {
            return Ok::<Option<u64>, laravel::Error>(Some(count));
        }

        location.delete().await?;
        Ok(None)
    })
    .await?;

    if let Some(count) = blocked_count {
        inertia::flash(
            "error",
            format!("Lokasi \"{name}\" tidak dapat dihapus karena masih digunakan oleh {count} unit penyimpanan."),
        )?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", format!("Data lokasi \"{name}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
