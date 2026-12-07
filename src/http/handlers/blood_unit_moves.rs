use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidatesRequest;

use crate::actions::blood_stock::move_blood_unit;
use crate::http::handlers::blood_units;
use crate::models::{BloodUnit, BloodUnitPolicy, Storage, User};

#[laravel::input]
pub struct MoveBloodUnitInput {
    #[validate(required, exists(Storage::id))]
    pub storage_id: Uuid,
    #[validate(max_length(50))]
    pub shelf_position: Option<String>,
    #[validate(max_length(500))]
    pub reason: Option<String>,
}

impl ValidatesRequest for MoveBloodUnitInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let unit: BloodUnit = request.model("blood_unit").await?;
        request.authorize(BloodUnitPolicy::move_storage, &unit).await?;

        Ok(true)
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    blood_unit: BloodUnit,
    Valid(input): Valid<MoveBloodUnitInput>,
) -> laravel::Result<Redirect> {
    let to_storage = Storage::find_or_fail(input.storage_id).await?;
    let unit = move_blood_unit(blood_unit, to_storage, input.shelf_position, &user, input.reason).await?;

    inertia::flash(
        "toast",
        format!("Kantong \"{}\" berhasil dipindahkan.", unit.bag_number),
    )?;

    Ok(redirect!(blood_units::show, &unit))
}
