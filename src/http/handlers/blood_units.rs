use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{ToSpan, civil::Date};
use laravel::validation::{InvalidInput, ValidatesRequest, invalid};
use serde::Serialize;

use crate::actions::blood_stock::{
    compute_return_due_date, is_unit_release_eligible, parse_datetime_input, record_movement,
    validate_storage_placement,
};
use crate::models::{
    AboGroup, Anticoagulant, BagType, BloodComponent, BloodReceipt, BloodReceiptStatus, BloodUnit, BloodUnitMovement,
    BloodUnitMovementType, BloodUnitPolicy, BloodUnitStatus, ImltdStatus, PhysicalCheckStatus, ReceiptVerificationMode,
    Rhesus, Storage, StorageStatus, StorageType, Supplier, SupplyScheme, SystemSetting, User,
};

#[laravel::query]
#[derive(Serialize)]
pub struct BloodUnitFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub blood_component_id: Option<Uuid>,
    pub abo_group: Option<AboGroup>,
    pub rhesus: Option<Rhesus>,
    pub status: Option<BloodUnitStatus>,
    pub storage_id: Option<Uuid>,
    pub supplier_uuid: Option<Uuid>,
    #[validate(max_length(32))]
    pub alert: Option<String>,
}

#[laravel::query]
pub struct CreateBloodUnitQuery {
    pub blood_receipt_id: Option<Uuid>,
}

#[laravel::input(fills = BloodUnit)]
pub struct BloodUnitInput {
    #[transform(uppercase)]
    #[validate(required, max_length(64), regex(r"\A[A-Z0-9\-_]+\z"))]
    pub bag_number: String,
    #[fill(skip)]
    #[transform(uppercase)]
    #[validate(max_length(8), regex(r"\A[A-Z0-9]+\z"))]
    pub division_code: Option<String>,
    #[validate(max_length(64))]
    pub tube_number: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(16), regex(r"\A[A-Z0-9]+\z"))]
    pub isbt_product_code: Option<String>,
    #[validate(required, exists(Supplier::uuid))]
    pub supplier_uuid: Uuid,
    #[validate(exists(BloodReceipt::id))]
    pub blood_receipt_id: Option<Uuid>,
    #[validate(required, exists(BloodComponent::id))]
    pub blood_component_id: Uuid,
    #[validate(exists(Storage::id))]
    pub storage_id: Option<Uuid>,
    #[validate(max_length(50))]
    pub shelf_position: Option<String>,
    #[validate(required)]
    pub abo_group: AboGroup,
    #[validate(required)]
    pub rhesus: Rhesus,
    #[validate(required, min_value(10), max_value(1000))]
    pub volume_ml: i32,
    #[serde(default)]
    pub bag_type: BagType,
    #[serde(default)]
    pub anticoagulant: Anticoagulant,
    #[validate(max_length(500))]
    pub special_attributes: Option<String>,
    #[fill(skip)]
    #[validate(required)]
    pub collected_at: String,
    #[fill(skip)]
    #[validate(required)]
    pub expires_at: String,
    #[fill(skip)]
    pub received_at: Option<String>,
    #[fill(skip)]
    pub return_due_date: Option<Date>,
    #[serde(default)]
    pub imltd_status: ImltdStatus,
    #[serde(default)]
    pub physical_check_status: PhysicalCheckStatus,
    #[serde(default)]
    pub blood_group_confirmed: bool,
    #[serde(default)]
    pub cold_chain_compromised: bool,
}

impl ValidatesRequest for BloodUnitInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("blood_unit").is_some() {
            let unit: BloodUnit = request.model("blood_unit").await?;
            request.authorize(BloodUnitPolicy::update, &unit).await?;
        } else {
            request.authorize(BloodUnitPolicy::create, ()).await?;
        }

        Ok(true)
    }
}

#[derive(Serialize)]
struct ComponentOption {
    id: Uuid,
    code: String,
    name: String,
    required_storage_type: StorageType,
    default_shelf_life_days: i32,
    default_volume_ml: Option<i32>,
    is_returnable: bool,
}

#[derive(Serialize)]
struct StorageOption {
    id: Uuid,
    code: Option<String>,
    name: String,
    #[serde(rename = "type")]
    storage_type: StorageType,
    status: StorageStatus,
    capacity: Option<i32>,
}

#[derive(Serialize)]
struct SupplierOption {
    uuid: Uuid,
    name: String,
    default_retention_days: Option<i32>,
    default_return_before_expiry_days: Option<i32>,
}

#[derive(Serialize)]
struct ReceiptOption {
    id: Uuid,
    receipt_number: String,
    supplier_uuid: Uuid,
    supply_scheme: SupplyScheme,
    retention_days: Option<i32>,
    return_due_date: Option<Date>,
    received_at: laravel::time::Timestamp,
    status: BloodReceiptStatus,
}

async fn load_form_options() -> laravel::Result<(
    Vec<ComponentOption>,
    Vec<StorageOption>,
    Vec<SupplierOption>,
    Vec<ReceiptOption>,
)> {
    let components = BloodComponent::query()
        .filter(BloodComponent::is_active.eq(true))
        .order_by(BloodComponent::code)
        .get()
        .await?
        .into_iter()
        .map(|component| ComponentOption {
            id: component.id,
            code: component.code,
            name: component.name,
            required_storage_type: component.required_storage_type,
            default_shelf_life_days: component.default_shelf_life_days,
            default_volume_ml: component.default_volume_ml,
            is_returnable: component.is_returnable,
        })
        .collect();

    let storages = Storage::query()
        .order_by(Storage::name)
        .get()
        .await?
        .into_iter()
        .map(|storage| StorageOption {
            id: storage.id,
            code: storage.code,
            name: storage.name,
            storage_type: storage.storage_type,
            status: storage.status,
            capacity: storage.capacity,
        })
        .collect();

    let suppliers = Supplier::query()
        .order_by(Supplier::is_active.desc())
        .order_by(Supplier::name)
        .get()
        .await?
        .into_iter()
        .map(|supplier| SupplierOption {
            uuid: supplier.uuid,
            name: supplier.name,
            default_retention_days: supplier.default_retention_days,
            default_return_before_expiry_days: supplier.default_return_before_expiry_days,
        })
        .collect();

    let receipts = BloodReceipt::query()
        .filter(BloodReceipt::status.ne(BloodReceiptStatus::Rejected))
        .order_by(BloodReceipt::received_at.desc())
        .limit(50)
        .get()
        .await?
        .into_iter()
        .map(|receipt| ReceiptOption {
            id: receipt.id,
            receipt_number: receipt.receipt_number,
            supplier_uuid: receipt.supplier_uuid,
            supply_scheme: receipt.supply_scheme,
            retention_days: receipt.retention_days,
            return_due_date: receipt.return_due_date,
            received_at: receipt.received_at,
            status: receipt.status,
        })
        .collect();

    Ok((components, storages, suppliers, receipts))
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BloodUnitFilters>,
) -> laravel::Result<Page> {
    user.authorize(BloodUnitPolicy::view_any, ()).await?;

    let settings = SystemSetting::current().await?;
    let now = laravel::now();
    let today = now.date();
    let return_due_cutoff = today
        .checked_add(i64::from(settings.return_due_warning_days).days())
        .unwrap_or(today);
    let expiry_cutoff = now
        .checked_add(i64::from(settings.expiry_warning_days).days())
        .map(|dt| dt.timestamp())
        .unwrap_or(now.timestamp());

    let alert_condition = match filters.alert.as_deref() {
        Some("return_due") => Some(
            BloodUnit::status.eq(BloodUnitStatus::Available)
                & BloodUnit::return_due_date.is_not_null()
                & BloodUnit::return_due_date.le(return_due_cutoff),
        ),
        Some("near_expiry") => Some(
            BloodUnit::status.eq(BloodUnitStatus::Available)
                & BloodUnit::expires_at.gt(now.timestamp())
                & BloodUnit::expires_at.le(expiry_cutoff),
        ),
        Some("expired") => Some(
            BloodUnit::status.is_in(BloodUnitStatus::ACTIVE_STORAGE_STATUSES)
                & BloodUnit::expires_at.le(now.timestamp()),
        ),
        _ => None,
    };

    let mut query = BloodUnit::query()
        .with((
            BloodUnit::blood_component,
            BloodUnit::supplier,
            BloodUnit::storage,
            BloodUnit::blood_receipt,
        ))
        .filter(filters.search.as_deref().map(|search| {
            BloodUnit::bag_number.contains(search)
                | BloodUnit::tube_number.contains(search)
                | BloodUnit::isbt_product_code.contains(search)
                | BloodUnit::shelf_position.contains(search)
        }))
        .filter(
            filters
                .blood_component_id
                .map(|id| BloodUnit::blood_component_id.eq(id)),
        )
        .filter(filters.abo_group.map(|abo| BloodUnit::abo_group.eq(abo)))
        .filter(filters.rhesus.map(|rh| BloodUnit::rhesus.eq(rh)))
        .filter(filters.status.map(|status| BloodUnit::status.eq(status)))
        .filter(filters.storage_id.map(|id| BloodUnit::storage_id.eq(id)))
        .filter(filters.supplier_uuid.map(|uuid| BloodUnit::supplier_uuid.eq(uuid)))
        .filter(alert_condition);

    if filters.alert.as_deref() == Some("return_due") {
        query = query.order_by(BloodUnit::return_due_date);
    }

    let units = query
        .order_by(BloodUnit::expires_at)
        .order_by(BloodUnit::id)
        .paginate(10)
        .await?
        .appends(&filters);

    let (components, storages, suppliers, _) = load_form_options().await?;

    Ok(inertia::render(
        "blood-units/Index",
        props! {
            units,
            filters,
            components,
            storages,
            suppliers,
            warning_days => settings.return_due_warning_days,
            expiry_warning_days => settings.expiry_warning_days,
        },
    ))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<CreateBloodUnitQuery>,
) -> laravel::Result<Page> {
    user.authorize(BloodUnitPolicy::create, ()).await?;

    let (components, storages, suppliers, receipts) = load_form_options().await?;
    let settings = SystemSetting::current().await?;

    Ok(inertia::render(
        "blood-units/Create",
        props! {
            components,
            storages,
            suppliers,
            receipts,
            default_blood_receipt_id => query.blood_receipt_id,
            receipt_verification_mode => settings.receipt_verification_mode,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BloodUnitInput>,
) -> laravel::Result<Redirect> {
    let division_code = input.division_code.clone().unwrap_or_else(|| "00".to_owned());

    let mut date_errors = InvalidInput::new();
    let collected_at = parse_datetime_input(&input.collected_at, false);
    if collected_at.is_none() {
        date_errors.add("collected_at", "Format tanggal pengambilan darah tidak valid.");
    }
    let expires_at = parse_datetime_input(&input.expires_at, true);
    if expires_at.is_none() {
        date_errors.add("expires_at", "Format tanggal kedaluwarsa tidak valid.");
    }
    if !date_errors.is_empty() {
        return Err(date_errors.into());
    }

    let collected_at = collected_at.expect("checked");
    let expires_at = expires_at.expect("checked");
    if expires_at <= collected_at {
        invalid!(expires_at => "Waktu kedaluwarsa harus lebih lambat dari waktu pengambilan darah.");
    }

    let parsed_received_at = match input.received_at.as_deref() {
        Some(raw) => Some(parse_datetime_input(raw, false).ok_or_else(|| {
            let mut errors = InvalidInput::new();
            errors.add("received_at", "Format waktu diterima tidak valid.");
            laravel::Error::from(errors)
        })?),
        None => None,
    };

    let Some(storage_id) = input.storage_id else {
        invalid!(storage_id => "Unit penyimpanan wajib dipilih untuk kantong darah baru.");
    };

    let unit = db::transaction(async |_| {
        let receipt = match input.blood_receipt_id {
            Some(receipt_id) => {
                db::table("blood_receipts")
                    .filter(col("id").eq(receipt_id))
                    .lock_for_update()
                    .value::<Uuid>("id")
                    .await?
                    .or_abort(404)?;

                let receipt = BloodReceipt::find_or_fail(receipt_id).await?;
                if receipt.status == BloodReceiptStatus::Rejected {
                    invalid!(blood_receipt_id => "Dokumen penerimaan yang ditolak tidak dapat ditambahkan kantong darah.");
                }
                if receipt.supplier_uuid != input.supplier_uuid {
                    invalid!(supplier_uuid => "Asal darah harus sama dengan instansi pada dokumen penerimaan yang dipilih.");
                }
                Some(receipt)
            }
            None => None,
        };

        db::table("storages")
            .filter(col("id").eq(storage_id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;
        let storage = Storage::find_or_fail(storage_id).await?;

        let duplicate = BloodUnit::query()
            .filter(BloodUnit::bag_number.eq(&input.bag_number))
            .filter(BloodUnit::division_code.eq(&division_code))
            .exists()
            .await?;
        if duplicate {
            invalid!(bag_number => "Kombinasi nomor kantong dan kode pembagian sudah terdaftar.");
        }

        let now = laravel::now().timestamp();
        let received_at = parsed_received_at.unwrap_or_else(|| receipt.as_ref().map_or(now, |r| r.received_at));

        let supplier = Supplier::find_or_fail(input.supplier_uuid).await?;
        let component = BloodComponent::find_or_fail(input.blood_component_id).await?;
        if !component.is_active {
            invalid!(blood_component_id => "Komponen darah yang dipilih sedang tidak aktif.");
        }
        let settings = SystemSetting::current().await?;

        let expires_date = expires_at.in_tz("UTC")?.date();
        let received_date = received_at.in_tz("UTC")?.date();

        let return_due_date = match input.return_due_date {
            Some(explicit_date) => Some(explicit_date),
            None => match &receipt {
                Some(r) if r.supply_scheme == SupplyScheme::Dropping && component.is_returnable => {
                    let by_policy = compute_return_due_date(
                        r.supply_scheme,
                        component.is_returnable,
                        received_date,
                        expires_date,
                        r.retention_days.or(supplier.default_retention_days),
                        supplier.default_return_before_expiry_days,
                    );
                    match (r.return_due_date, by_policy) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (Some(a), None) => Some(a).filter(|d| *d < expires_date),
                        (None, Some(b)) => Some(b),
                        (None, None) => None,
                    }
                }
                None if component.is_returnable && supplier.default_retention_days.is_some() => {
                    compute_return_due_date(
                        SupplyScheme::Dropping,
                        component.is_returnable,
                        received_date,
                        expires_date,
                        supplier.default_retention_days,
                        supplier.default_return_before_expiry_days,
                    )
                }
                _ => None,
            },
        };

        if let Some(due_date) = return_due_date
            && due_date >= expires_date
        {
            invalid!(return_due_date => "Tanggal jatuh tempo retur harus lebih awal dari tanggal kedaluwarsa.");
        }

        validate_storage_placement(&storage, &component, &settings, None, false).await?;

        let quality_ok = input.imltd_status == ImltdStatus::NonReactive
            && input.physical_check_status == PhysicalCheckStatus::Pass
            && !input.cold_chain_compromised
            && expires_at > now;

        let receipt_verified = match &receipt {
            Some(r) => r.status == BloodReceiptStatus::Verified,
            None => settings.receipt_verification_mode == ReceiptVerificationMode::DirectAvailable,
        };

        let (initial_status, status_reason) = if quality_ok && receipt_verified {
            (BloodUnitStatus::Available, None)
        } else if !quality_ok {
            (
                BloodUnitStatus::Quarantined,
                Some("Menunggu tinjauan mutu/suhu atau kedaluwarsa".to_owned()),
            )
        } else {
            (
                BloodUnitStatus::Quarantined,
                Some("Menunggu verifikasi penerimaan BDRS".to_owned()),
            )
        };

        let unit = create!(BloodUnit {
            division_code,
            collected_at,
            received_at,
            return_due_date,
            expires_at,
            status: initial_status,
            status_reason: status_reason.clone(),
            created_by: user.id,
            ..input
        })
        .await?;

        record_movement(
            unit.id,
            BloodUnitMovementType::Receive,
            None,
            unit.storage_id,
            None,
            unit.status,
            user.id,
            status_reason,
            now,
        )
        .await?;

        Ok::<BloodUnit, laravel::Error>(unit)
    })
    .await?;

    inertia::flash(
        "toast",
        format!(
            "Kantong darah \"{}\" ({}) berhasil ditambahkan.",
            unit.bag_number, unit.division_code
        ),
    )?;

    Ok(redirect!(show, &unit))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut blood_unit: BloodUnit) -> laravel::Result<Page> {
    user.authorize(BloodUnitPolicy::view, &blood_unit).await?;

    blood_unit
        .load((
            BloodUnit::supplier,
            BloodUnit::blood_component,
            BloodUnit::storage.with(Storage::location),
            BloodUnit::blood_receipt,
            BloodUnit::movements.query(|query| {
                query
                    .with((
                        BloodUnitMovement::from_storage,
                        BloodUnitMovement::to_storage,
                        BloodUnitMovement::actor,
                    ))
                    .order_by(BloodUnitMovement::occurred_at.desc())
                    .order_by(BloodUnitMovement::created_at.desc())
            }),
        ))
        .await?;

    let active_storages: Vec<StorageOption> = Storage::query()
        .filter(Storage::status.eq(StorageStatus::Active))
        .order_by(Storage::name)
        .get()
        .await?
        .into_iter()
        .map(|storage| StorageOption {
            id: storage.id,
            code: storage.code,
            name: storage.name,
            storage_type: storage.storage_type,
            status: storage.status,
            capacity: storage.capacity,
        })
        .collect();

    let can_update = user.has_permission("blood_units.update").await?;
    let can_quarantine = user.has_permission("blood_units.quarantine").await?;
    let can_discard = user.has_permission("blood_units.discard").await?;

    let allowed_transitions: Vec<BloodUnitStatus> = blood_unit
        .status
        .allowed_manual_targets()
        .into_iter()
        .filter(|target| match target {
            BloodUnitStatus::Discarded => can_discard,
            BloodUnitStatus::Quarantined => can_quarantine,
            _ => can_update,
        })
        .collect();
    let release_eligible = is_unit_release_eligible(&blood_unit, laravel::now().timestamp());

    Ok(inertia::render(
        "blood-units/Show",
        props! {
            unit => blood_unit,
            storages => active_storages,
            allowed_transitions,
            release_eligible,
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, blood_unit: BloodUnit) -> laravel::Result<Response> {
    user.authorize(BloodUnitPolicy::update, &blood_unit).await?;

    if matches!(
        blood_unit.status,
        BloodUnitStatus::Discarded | BloodUnitStatus::Transfused | BloodUnitStatus::ReturnedToSupplier
    ) {
        inertia::flash(
            "error",
            "Kantong yang sudah dimusnahkan, ditransfusikan, atau dikembalikan tidak dapat diubah.",
        )?;
        return Ok(redirect!(show, &blood_unit).into_response());
    }

    let (components, storages, suppliers, receipts) = load_form_options().await?;

    Ok(inertia::render(
        "blood-units/Edit",
        props! {
            unit => blood_unit,
            components,
            storages,
            suppliers,
            receipts,
        },
    )
    .into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    blood_unit: BloodUnit,
    Valid(input): Valid<BloodUnitInput>,
) -> laravel::Result<Redirect> {
    let division_code = input.division_code.clone().unwrap_or_else(|| "00".to_owned());

    let mut date_errors = InvalidInput::new();
    let collected_at = parse_datetime_input(&input.collected_at, false);
    if collected_at.is_none() {
        date_errors.add("collected_at", "Format tanggal pengambilan darah tidak valid.");
    }
    let expires_at = parse_datetime_input(&input.expires_at, true);
    if expires_at.is_none() {
        date_errors.add("expires_at", "Format tanggal kedaluwarsa tidak valid.");
    }
    if !date_errors.is_empty() {
        return Err(date_errors.into());
    }

    let collected_at = collected_at.expect("checked");
    let expires_at = expires_at.expect("checked");
    if expires_at <= collected_at {
        invalid!(expires_at => "Waktu kedaluwarsa harus lebih lambat dari waktu pengambilan darah.");
    }

    let expires_date = expires_at.in_tz("UTC")?.date();
    if let Some(due_date) = input.return_due_date
        && due_date >= expires_date
    {
        invalid!(return_due_date => "Tanggal jatuh tempo retur harus lebih awal dari tanggal kedaluwarsa.");
    }

    let parsed_received_at = match input.received_at.as_deref() {
        Some(raw) => Some(parse_datetime_input(raw, false).ok_or_else(|| {
            let mut errors = InvalidInput::new();
            errors.add("received_at", "Format waktu diterima tidak valid.");
            laravel::Error::from(errors)
        })?),
        None => None,
    };

    let (updated_unit, auto_quarantined) = db::transaction(async |_| {
        if let Some(receipt_id) = input.blood_receipt_id {
            db::table("blood_receipts")
                .filter(col("id").eq(receipt_id))
                .lock_for_update()
                .value::<Uuid>("id")
                .await?
                .or_abort(404)?;
        }

        if let Some(storage_id) = input.storage_id {
            db::table("storages")
                .filter(col("id").eq(storage_id))
                .lock_for_update()
                .value::<Uuid>("id")
                .await?
                .or_abort(404)?;
        }

        db::table("blood_units")
            .filter(col("id").eq(blood_unit.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut locked_unit = BloodUnit::find_or_fail(blood_unit.id).await?;
        if matches!(
            locked_unit.status,
            BloodUnitStatus::Discarded | BloodUnitStatus::Transfused | BloodUnitStatus::ReturnedToSupplier
        ) {
            invalid!(bag_number => "Kantong yang sudah dimusnahkan, ditransfusikan, atau dikembalikan tidak dapat diubah.");
        }

        let duplicate = BloodUnit::query()
            .filter(BloodUnit::bag_number.eq(&input.bag_number))
            .filter(BloodUnit::division_code.eq(&division_code))
            .filter(BloodUnit::id.ne(locked_unit.id))
            .exists()
            .await?;
        if duplicate {
            invalid!(bag_number => "Kombinasi nomor kantong dan kode pembagian sudah digunakan kantong lain.");
        }

        if let Some(receipt_id) = input.blood_receipt_id {
            let receipt = BloodReceipt::find_or_fail(receipt_id).await?;
            if receipt.status == BloodReceiptStatus::Rejected {
                invalid!(blood_receipt_id => "Dokumen penerimaan yang ditolak tidak dapat dihubungkan ke kantong darah.");
            }
            if receipt.supplier_uuid != input.supplier_uuid {
                invalid!(supplier_uuid => "Asal darah harus sama dengan instansi pada dokumen penerimaan yang dipilih.");
            }
        }

        let component = BloodComponent::find_or_fail(input.blood_component_id).await?;
        if input.blood_component_id != locked_unit.blood_component_id && !component.is_active {
            invalid!(blood_component_id => "Komponen darah yang dipilih sedang tidak aktif.");
        }
        let settings = SystemSetting::current().await?;

        if locked_unit.status.is_in_storage() && input.storage_id.is_none() {
            invalid!(storage_id => "Unit penyimpanan wajib dipilih untuk kantong yang masih berada di penyimpanan.");
        }

        let storage_changed = input.storage_id != locked_unit.storage_id;
        if storage_changed {
            user.authorize(BloodUnitPolicy::move_storage, &locked_unit).await?;
        }

        if let Some(storage_id) = input.storage_id {
            let storage = Storage::find_or_fail(storage_id).await?;
            validate_storage_placement(&storage, &component, &settings, Some(locked_unit.id), true).await?;
        }

        let received_at = parsed_received_at.unwrap_or(locked_unit.received_at);
        let return_due_date = input.return_due_date;

        let now = laravel::now().timestamp();
        let quality_ok = input.imltd_status == ImltdStatus::NonReactive
            && input.physical_check_status == PhysicalCheckStatus::Pass
            && !input.cold_chain_compromised
            && expires_at > now;

        let auto_quarantine = locked_unit.status == BloodUnitStatus::Available && !quality_ok;
        let old_storage_id = locked_unit.storage_id;
        let old_status = locked_unit.status;
        let next_status = if auto_quarantine {
            BloodUnitStatus::Quarantined
        } else {
            old_status
        };
        let next_status_reason = if auto_quarantine {
            Some("Otomatis dikarantina karena perubahan data mutu/suhu/kedaluwarsa".to_owned())
        } else {
            locked_unit.status_reason.clone()
        };

        update!(locked_unit {
            division_code,
            collected_at,
            received_at,
            return_due_date,
            expires_at,
            status: next_status,
            status_reason: next_status_reason.clone(),
            updated_by: Some(user.id),
            ..input
        })
        .await?;

        if storage_changed {
            record_movement(
                locked_unit.id,
                BloodUnitMovementType::MoveStorage,
                old_storage_id,
                locked_unit.storage_id,
                Some(old_status),
                old_status,
                user.id,
                Some("Pemindahan penyimpanan melalui ubah data kantong".to_owned()),
                now,
            )
            .await?;
        }

        if auto_quarantine {
            record_movement(
                locked_unit.id,
                BloodUnitMovementType::Quarantine,
                locked_unit.storage_id,
                locked_unit.storage_id,
                Some(old_status),
                BloodUnitStatus::Quarantined,
                user.id,
                next_status_reason,
                now,
            )
            .await?;
        }

        Ok::<(BloodUnit, bool), laravel::Error>((locked_unit, auto_quarantine))
    })
    .await?;

    if auto_quarantined {
        inertia::flash(
            "toast",
            format!(
                "Data kantong \"{}\" diperbarui dan otomatis dipindahkan ke Karantina karena kondisi mutu/suhu/kedaluwarsa.",
                updated_unit.bag_number
            ),
        )?;
    } else {
        inertia::flash(
            "toast",
            format!("Data kantong \"{}\" berhasil diperbarui.", updated_unit.bag_number),
        )?;
    }

    Ok(redirect!(show, &updated_unit))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, blood_unit: BloodUnit) -> laravel::Result<Redirect> {
    user.authorize(BloodUnitPolicy::delete, &blood_unit).await?;

    let deleted_label = db::transaction(async |_| {
        db::table("blood_units")
            .filter(col("id").eq(blood_unit.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let locked_unit = BloodUnit::find_or_fail(blood_unit.id).await?;
        if !matches!(
            locked_unit.status,
            BloodUnitStatus::Quarantined | BloodUnitStatus::Discarded
        ) {
            return Ok::<Option<String>, laravel::Error>(None);
        }

        let label = format!("{} ({})", locked_unit.bag_number, locked_unit.division_code);
        locked_unit.delete().await?;
        Ok(Some(label))
    })
    .await?;

    let Some(label) = deleted_label else {
        inertia::flash(
            "error",
            "Hanya kantong berstatus Karantina atau Dimusnahkan yang boleh dihapus.",
        )?;
        return Ok(Redirect::back());
    };

    inertia::flash("toast", format!("Data kantong \"{label}\" berhasil dihapus."))?;

    Ok(redirect!(index))
}
