use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde::Serialize;

use crate::models::{BloodComponent, BloodComponentPolicy, BloodUnit, StorageType, User};

#[laravel::query]
#[derive(Serialize)]
pub struct BloodComponentFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub required_storage_type: Option<StorageType>,
    pub is_active: Option<bool>,
}

#[laravel::input(fills = BloodComponent)]
pub struct BloodComponentInput {
    #[transform(uppercase)]
    #[validate(required, max_length(20), regex(r"\A[A-Z0-9_]+\z"))]
    pub code: String,
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(max_length(16), regex(r"\A[A-Z0-9]+\z"))]
    pub isbt_code: Option<String>,
    #[validate(required)]
    pub required_storage_type: StorageType,
    #[validate(required, between(-100.0, 60.0))]
    pub min_temp_c: Decimal,
    #[validate(required, between(-100.0, 60.0))]
    pub max_temp_c: Decimal,
    #[validate(required, min_value(1), max_value(3650))]
    pub default_shelf_life_days: i32,
    #[validate(min_value(1), max_value(2000))]
    pub default_volume_ml: Option<i32>,
    #[validate(required, min_value(0), max_value(10000))]
    pub min_stock_threshold: i32,
    #[serde(default)]
    pub is_returnable: bool,
    #[serde(default)]
    pub is_active: bool,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

impl ValidatesRequest for BloodComponentInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("blood_component").is_some() {
            let component: BloodComponent = request.model("blood_component").await?;
            request.authorize(BloodComponentPolicy::update, &component).await?;
        } else {
            request.authorize(BloodComponentPolicy::create, ()).await?;
        }

        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if request.route("blood_component").is_some() {
            let component: BloodComponent = request.model("blood_component").await?;
            return Ok(rules.field("code", [Rule::unique(BloodComponent::code).ignore(component.id)]));
        }

        Ok(rules.field("code", [Rule::unique(BloodComponent::code)]))
    }
}

fn validate_temp_range(input: &BloodComponentInput) -> laravel::Result<()> {
    if input.min_temp_c > input.max_temp_c {
        invalid!(max_temp_c => "Suhu maksimum harus lebih besar atau sama dengan suhu minimum.");
    }

    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BloodComponentFilters>,
) -> laravel::Result<Page> {
    user.authorize(BloodComponentPolicy::view_any, ()).await?;

    let components = BloodComponent::query()
        .filter(filters.search.as_deref().map(|search| {
            BloodComponent::code.contains(search)
                | BloodComponent::name.contains(search)
                | BloodComponent::isbt_code.contains(search)
                | BloodComponent::description.contains(search)
        }))
        .filter(
            filters
                .required_storage_type
                .map(|storage_type| BloodComponent::required_storage_type.eq(storage_type)),
        )
        .filter(
            filters
                .is_active
                .map(|is_active| BloodComponent::is_active.eq(is_active)),
        )
        .order_by(BloodComponent::is_active.desc())
        .order_by(BloodComponent::code)
        .order_by(BloodComponent::id)
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "blood-components/Index",
        props! { components, filters },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(BloodComponentPolicy::create, ()).await?;

    Ok(inertia::render("blood-components/Create", props! {}))
}

pub async fn store(Valid(input): Valid<BloodComponentInput>) -> laravel::Result<Redirect> {
    validate_temp_range(&input)?;

    let component = create!(BloodComponent { ..input }).await?;

    inertia::flash(
        "toast",
        format!(
            "Komponen darah \"{}\" ({}) berhasil ditambahkan.",
            component.name, component.code
        ),
    )?;

    Ok(redirect!(index))
}

pub async fn show(Authenticated(user): Authenticated<User>, blood_component: BloodComponent) -> laravel::Result<Page> {
    user.authorize(BloodComponentPolicy::view, &blood_component).await?;

    Ok(inertia::render(
        "blood-components/Show",
        props! { component => blood_component },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, blood_component: BloodComponent) -> laravel::Result<Page> {
    user.authorize(BloodComponentPolicy::update, &blood_component).await?;

    Ok(inertia::render(
        "blood-components/Edit",
        props! { component => blood_component },
    ))
}

pub async fn update(
    mut blood_component: BloodComponent,
    Valid(input): Valid<BloodComponentInput>,
) -> laravel::Result<Redirect> {
    validate_temp_range(&input)?;

    update!(blood_component { ..input }).await?;

    inertia::flash(
        "toast",
        format!(
            "Komponen darah \"{}\" ({}) berhasil diperbarui.",
            blood_component.name, blood_component.code
        ),
    )?;

    Ok(redirect!(show, &blood_component))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    blood_component: BloodComponent,
) -> laravel::Result<Redirect> {
    user.authorize(BloodComponentPolicy::delete, &blood_component).await?;

    let label = format!("{} ({})", blood_component.name, blood_component.code);
    let blocked_count = db::transaction(async |_| {
        db::table("blood_components")
            .filter(col("id").eq(blood_component.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let count: u64 = BloodUnit::query()
            .filter(BloodUnit::blood_component_id.eq(blood_component.id))
            .count()
            .await?;
        if count > 0 {
            return Ok::<Option<u64>, laravel::Error>(Some(count));
        }

        let locked = BloodComponent::find_or_fail(blood_component.id).await?;
        locked.delete().await?;
        Ok(None)
    })
    .await?;

    if let Some(count) = blocked_count {
        inertia::flash(
            "error",
            format!(
                "Komponen darah \"{label}\" tidak dapat dihapus karena masih digunakan oleh {count} kantong darah."
            ),
        )?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", format!("Komponen darah \"{label}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
