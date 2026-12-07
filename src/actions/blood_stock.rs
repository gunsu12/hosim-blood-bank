use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use laravel::time::{
    Timestamp, ToSpan,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use laravel::validation::invalid;

use crate::models::{
    BloodComponent, BloodReceipt, BloodReceiptStatus, BloodUnit, BloodUnitMovement, BloodUnitMovementType,
    BloodUnitStatus, ImltdStatus, PhysicalCheckStatus, Storage, StorageStatus, StorageType, SupplyScheme,
    SystemSetting, User,
};

pub fn parse_datetime_input(raw: &str, default_end_of_day: bool) -> Option<Timestamp> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Some(ts);
    }

    for pattern in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(dt) = DateTime::strptime(pattern, trimmed) {
            return TimeZone::UTC.to_timestamp(dt).ok();
        }
    }

    if let Ok(date) = Date::strptime("%Y-%m-%d", trimmed) {
        let dt = if default_end_of_day {
            date.at(23, 59, 59, 0)
        } else {
            date.at(0, 0, 0, 0)
        };
        return TimeZone::UTC.to_timestamp(dt).ok();
    }

    None
}

pub fn generate_receipt_number() -> String {
    let date_part = laravel::now().format("%Y%m%d");
    let suffix = str::random(6).to_ascii_uppercase();
    format!("RCV-{date_part}-{suffix}")
}

pub fn compute_return_due_date(
    supply_scheme: SupplyScheme,
    is_returnable: bool,
    received_date: Date,
    expires_date: Date,
    retention_days: Option<i32>,
    return_before_expiry_days: Option<i32>,
) -> Option<Date> {
    if supply_scheme != SupplyScheme::Dropping || !is_returnable {
        return None;
    }

    let candidate_a = retention_days
        .filter(|days| *days > 0)
        .and_then(|days| received_date.checked_add(i64::from(days).days()).ok());

    let candidate_b = return_before_expiry_days
        .filter(|days| *days > 0)
        .and_then(|days| expires_date.checked_sub(i64::from(days).days()).ok());

    let chosen = match (candidate_a, candidate_b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }?;

    (chosen < expires_date).then_some(chosen)
}

pub async fn validate_storage_placement(
    storage: &Storage,
    component: &BloodComponent,
    settings: &SystemSetting,
    exclude_unit_id: Option<Uuid>,
    allow_cool_box: bool,
) -> laravel::Result<()> {
    if storage.status != StorageStatus::Active {
        invalid!(
            storage_id => format!(
                "Unit penyimpanan \"{}\" sedang tidak aktif dan tidak dapat menerima stok.",
                storage.name
            )
        );
    }

    if settings.enforce_storage_component_match {
        let allowed_cool_box = allow_cool_box && storage.storage_type == StorageType::CoolBox;
        if storage.storage_type != component.required_storage_type && !allowed_cool_box {
            invalid!(
                storage_id => format!(
                    "Tipe unit penyimpanan \"{}\" tidak sesuai untuk komponen {} ({}).",
                    storage.name, component.name, component.code
                )
            );
        }
    }

    if settings.enforce_storage_capacity
        && let Some(capacity) = storage.capacity
    {
        let mut query = BloodUnit::query()
            .filter(BloodUnit::storage_id.eq(storage.id))
            .filter(BloodUnit::status.is_in(BloodUnitStatus::ACTIVE_STORAGE_STATUSES));

        if let Some(unit_id) = exclude_unit_id {
            query = query.filter(BloodUnit::id.ne(unit_id));
        }

        let current_count = query.count().await?;
        if u64::try_from(capacity).is_ok_and(|cap| current_count >= cap) {
            invalid!(
                storage_id => format!(
                    "Kapasitas unit penyimpanan \"{}\" sudah penuh ({}/{} kantong).",
                    storage.name, current_count, capacity
                )
            );
        }
    }

    Ok(())
}

pub fn is_unit_release_eligible(unit: &BloodUnit, now: Timestamp) -> bool {
    unit.imltd_status == ImltdStatus::NonReactive
        && unit.physical_check_status == PhysicalCheckStatus::Pass
        && !unit.cold_chain_compromised
        && unit.expires_at > now
}

#[allow(clippy::too_many_arguments)]
pub async fn record_movement(
    blood_unit_id: Uuid,
    action_type: BloodUnitMovementType,
    from_storage_id: Option<Uuid>,
    to_storage_id: Option<Uuid>,
    from_status: Option<BloodUnitStatus>,
    to_status: BloodUnitStatus,
    actor_id: u64,
    reason: Option<String>,
    occurred_at: Timestamp,
) -> laravel::Result<BloodUnitMovement> {
    create!(BloodUnitMovement {
        blood_unit_id,
        action_type,
        from_storage_id,
        to_storage_id,
        from_status,
        to_status,
        actor_id,
        reason,
        occurred_at,
    })
    .await
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyReceiptSummary {
    pub released: usize,
    pub kept_quarantined: usize,
}

pub async fn verify_blood_receipt(receipt: BloodReceipt, verifier: &User) -> laravel::Result<VerifyReceiptSummary> {
    db::transaction(async |_| {
        db::table("blood_receipts")
            .filter(col("id").eq(receipt.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut receipt = BloodReceipt::find_or_fail(receipt.id).await?;
        if receipt.status != BloodReceiptStatus::Draft {
            invalid!(status => "Hanya penerimaan berstatus Draft yang dapat diverifikasi.");
        }

        let now = laravel::now().timestamp();
        update!(receipt {
            status: BloodReceiptStatus::Verified,
            verified_by: Some(verifier.id),
            verified_at: Some(now),
        })
        .await?;

        let unit_ids = BloodUnit::query()
            .filter(BloodUnit::blood_receipt_id.eq(receipt.id))
            .filter(BloodUnit::status.eq(BloodUnitStatus::Quarantined))
            .order_by(BloodUnit::id)
            .get()
            .await?
            .into_iter()
            .map(|unit| unit.id)
            .collect::<Vec<_>>();

        let mut released = 0;
        let mut kept_quarantined = 0;

        for unit_id in unit_ids {
            if db::table("blood_units")
                .filter(col("id").eq(unit_id))
                .lock_for_update()
                .value::<Uuid>("id")
                .await?
                .is_none()
            {
                continue;
            }

            let mut unit = BloodUnit::find_or_fail(unit_id).await?;
            if unit.status != BloodUnitStatus::Quarantined {
                continue;
            }

            if is_unit_release_eligible(&unit, now) && unit.storage_id.is_some() {
                let storage_id = unit.storage_id;
                let from_status = unit.status;
                update!(unit {
                    status: BloodUnitStatus::Available,
                    status_reason: None::<String>,
                    updated_by: Some(verifier.id),
                })
                .await?;

                record_movement(
                    unit.id,
                    BloodUnitMovementType::ReleaseToAvailable,
                    storage_id,
                    storage_id,
                    Some(from_status),
                    BloodUnitStatus::Available,
                    verifier.id,
                    Some(format!("Verifikasi penerimaan {}", receipt.receipt_number)),
                    now,
                )
                .await?;
                released += 1;
            } else {
                kept_quarantined += 1;
            }
        }

        Ok(VerifyReceiptSummary {
            released,
            kept_quarantined,
        })
    })
    .await
}

pub async fn move_blood_unit(
    unit: BloodUnit,
    to_storage: Storage,
    shelf_position: Option<String>,
    actor: &User,
    reason: Option<String>,
) -> laravel::Result<BloodUnit> {
    db::transaction(async |_| {
        db::table("storages")
            .filter(col("id").eq(to_storage.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        db::table("blood_units")
            .filter(col("id").eq(unit.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let to_storage = Storage::find_or_fail(to_storage.id).await?;
        let mut unit = BloodUnit::find_or_fail(unit.id).await?;

        if !unit.status.is_in_storage() {
            invalid!(storage_id => "Kantong yang sudah keluar atau dimusnahkan tidak dapat dipindahkan.");
        }

        let component = BloodComponent::find_or_fail(unit.blood_component_id).await?;
        let settings = SystemSetting::current().await?;

        validate_storage_placement(&to_storage, &component, &settings, Some(unit.id), true).await?;

        let from_storage_id = unit.storage_id;
        let current_status = unit.status;
        let now = laravel::now().timestamp();

        update!(unit {
            storage_id: Some(to_storage.id),
            shelf_position,
            updated_by: Some(actor.id),
        })
        .await?;

        record_movement(
            unit.id,
            BloodUnitMovementType::MoveStorage,
            from_storage_id,
            Some(to_storage.id),
            Some(current_status),
            current_status,
            actor.id,
            reason,
            now,
        )
        .await?;

        Ok(unit)
    })
    .await
}

pub async fn transition_blood_unit_status(
    unit: BloodUnit,
    target_status: BloodUnitStatus,
    actor: &User,
    reason: Option<String>,
    manual_only: bool,
) -> laravel::Result<BloodUnit> {
    let normalized_reason = reason
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());

    db::transaction(async |_| {
        db::table("blood_units")
            .filter(col("id").eq(unit.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut unit = BloodUnit::find_or_fail(unit.id).await?;

        if !unit.status.can_transition_to(target_status)
            || (manual_only && !unit.status.allowed_manual_targets().contains(&target_status))
        {
            invalid!(status => "Perubahan status kantong darah tidak diizinkan dari status saat ini.");
        }

        let now = laravel::now().timestamp();

        if target_status == BloodUnitStatus::Available {
            if unit.storage_id.is_none() {
                invalid!(status => "Kantong harus ditempatkan di unit penyimpanan sebelum berstatus Available.");
            }
            if !is_unit_release_eligible(&unit, now) {
                invalid!(status => "Kantong belum memenuhi syarat mutu (IMLTD non-reaktif, cek fisik lolos, bebas kendala cold chain, dan belum kedaluwarsa).");
            }
        }

        if matches!(target_status, BloodUnitStatus::Quarantined | BloodUnitStatus::Discarded)
            && normalized_reason.is_none()
        {
            invalid!(reason => "Alasan wajib diisi untuk status Karantina atau Dimusnahkan.");
        }

        let clears_storage = matches!(
            target_status,
            BloodUnitStatus::Discarded | BloodUnitStatus::ReturnedToSupplier | BloodUnitStatus::Transfused
        );

        let action_type = match target_status {
            BloodUnitStatus::Available => BloodUnitMovementType::ReleaseToAvailable,
            BloodUnitStatus::Reserved => BloodUnitMovementType::Reserve,
            BloodUnitStatus::ReturnScheduled => BloodUnitMovementType::ScheduleReturn,
            BloodUnitStatus::ReturnedToSupplier => BloodUnitMovementType::ReturnToSupplier,
            BloodUnitStatus::Issued => BloodUnitMovementType::Issue,
            BloodUnitStatus::Transfused => BloodUnitMovementType::Transfused,
            BloodUnitStatus::Quarantined => BloodUnitMovementType::Quarantine,
            BloodUnitStatus::Expired => BloodUnitMovementType::Expire,
            BloodUnitStatus::Discarded => BloodUnitMovementType::Discard,
        };

        let from_storage_id = unit.storage_id;
        let to_storage_id = if clears_storage { None } else { from_storage_id };
        let from_status = unit.status;
        let next_shelf = if clears_storage {
            None::<String>
        } else {
            unit.shelf_position.clone()
        };

        update!(unit {
            status: target_status,
            status_reason: normalized_reason.clone(),
            storage_id: to_storage_id,
            shelf_position: next_shelf,
            updated_by: Some(actor.id),
        })
        .await?;

        record_movement(
            unit.id,
            action_type,
            from_storage_id,
            to_storage_id,
            Some(from_status),
            target_status,
            actor.id,
            normalized_reason,
            now,
        )
        .await?;

        Ok(unit)
    })
    .await
}
