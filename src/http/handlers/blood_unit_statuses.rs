use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::actions::blood_stock::transition_blood_unit_status;
use crate::http::handlers::blood_units;
use crate::models::{BloodUnit, BloodUnitPolicy, BloodUnitStatus, User};

#[laravel::input]
pub struct UpdateBloodUnitStatusInput {
    #[validate(required)]
    pub status: BloodUnitStatus,
    #[validate(max_length(500))]
    pub reason: Option<String>,
}

impl ValidatesRequest for UpdateBloodUnitStatusInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let unit: BloodUnit = request.model("blood_unit").await?;
        request.authorize(BloodUnitPolicy::update_status, &unit).await?;

        Ok(true)
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    blood_unit: BloodUnit,
    Valid(input): Valid<UpdateBloodUnitStatusInput>,
) -> laravel::Result<Redirect> {
    match input.status {
        BloodUnitStatus::Discarded => user.authorize(BloodUnitPolicy::discard, &blood_unit).await?,
        BloodUnitStatus::Quarantined => user.authorize(BloodUnitPolicy::quarantine, &blood_unit).await?,
        _ => user.authorize(BloodUnitPolicy::update, &blood_unit).await?,
    }

    let unit = transition_blood_unit_status(blood_unit, input.status, &user, input.reason, true).await?;

    inertia::flash(
        "toast",
        format!("Status kantong \"{}\" berhasil diperbarui.", unit.bag_number),
    )?;

    Ok(redirect!(blood_units::show, &unit))
}
