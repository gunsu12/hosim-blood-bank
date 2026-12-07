use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{ToSpan, civil::Date};
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::actions::blood_stock::{generate_receipt_number, parse_datetime_input};
use crate::models::{
    BloodReceipt, BloodReceiptPolicy, BloodReceiptStatus, BloodUnit, Supplier, SupplyScheme, SystemSetting,
    TransportCondition, User,
};

#[laravel::query]
#[derive(Serialize)]
pub struct BloodReceiptFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub supplier_uuid: Option<Uuid>,
    pub supply_scheme: Option<SupplyScheme>,
    pub status: Option<BloodReceiptStatus>,
}

#[laravel::input(fills = BloodReceipt)]
pub struct BloodReceiptInput {
    #[validate(required, exists(Supplier::uuid))]
    pub supplier_uuid: Uuid,
    #[validate(max_length(100))]
    pub delivery_note_number: Option<String>,
    #[serde(default)]
    pub supply_scheme: SupplyScheme,
    #[validate(min_value(1), max_value(365))]
    pub retention_days: Option<i32>,
    #[fill(skip)]
    pub return_due_date: Option<Date>,
    #[fill(skip)]
    #[validate(required)]
    pub received_at: String,
    #[validate(between(-100.0, 60.0))]
    pub arrival_temp_c: Option<Decimal>,
    #[serde(default)]
    pub transport_condition: TransportCondition,
    #[validate(max_length(150))]
    pub delivered_by: Option<String>,
    #[validate(max_length(1000))]
    pub notes: Option<String>,
}

impl ValidatesRequest for BloodReceiptInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("blood_receipt").is_some() {
            let receipt: BloodReceipt = request.model("blood_receipt").await?;
            request.authorize(BloodReceiptPolicy::update, &receipt).await?;
        } else {
            request.authorize(BloodReceiptPolicy::create, ()).await?;
        }

        Ok(true)
    }
}

#[derive(Serialize)]
struct SupplierOption {
    uuid: Uuid,
    name: String,
    facility_code: Option<String>,
    default_retention_days: Option<i32>,
    default_return_before_expiry_days: Option<i32>,
}

async fn supplier_options() -> laravel::Result<Vec<SupplierOption>> {
    let suppliers = Supplier::query()
        .order_by(Supplier::is_active.desc())
        .order_by(Supplier::name)
        .get()
        .await?;

    Ok(suppliers
        .into_iter()
        .map(|supplier| SupplierOption {
            uuid: supplier.uuid,
            name: supplier.name,
            facility_code: supplier.facility_code,
            default_retention_days: supplier.default_retention_days,
            default_return_before_expiry_days: supplier.default_return_before_expiry_days,
        })
        .collect())
}

fn resolve_return_policy(
    supply_scheme: SupplyScheme,
    supplier: &Supplier,
    received_date: Date,
    input_retention: Option<i32>,
    input_return_due: Option<Date>,
) -> (Option<i32>, Option<Date>) {
    if supply_scheme != SupplyScheme::Dropping {
        return (None, None);
    }

    let retention_days = input_retention.or(supplier.default_retention_days);
    let return_due_date = input_return_due.or_else(|| {
        retention_days
            .filter(|days| *days > 0)
            .and_then(|days| received_date.checked_add(i64::from(days).days()).ok())
    });

    (retention_days, return_due_date)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BloodReceiptFilters>,
) -> laravel::Result<Page> {
    user.authorize(BloodReceiptPolicy::view_any, ()).await?;

    let receipts = BloodReceipt::query()
        .with((BloodReceipt::supplier, BloodReceipt::receiver))
        .with_count(BloodReceipt::blood_units)
        .filter(filters.search.as_deref().map(|search| {
            BloodReceipt::receipt_number.contains(search)
                | BloodReceipt::delivery_note_number.contains(search)
                | BloodReceipt::delivered_by.contains(search)
        }))
        .filter(filters.supplier_uuid.map(|uuid| BloodReceipt::supplier_uuid.eq(uuid)))
        .filter(
            filters
                .supply_scheme
                .map(|scheme| BloodReceipt::supply_scheme.eq(scheme)),
        )
        .filter(filters.status.map(|status| BloodReceipt::status.eq(status)))
        .order_by(BloodReceipt::received_at.desc())
        .order_by(BloodReceipt::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    let suppliers = supplier_options().await?;

    Ok(inertia::render(
        "blood-receipts/Index",
        props! { receipts, filters, suppliers },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(BloodReceiptPolicy::create, ()).await?;

    let suppliers = supplier_options().await?;
    let settings = SystemSetting::current().await?;

    Ok(inertia::render(
        "blood-receipts/Create",
        props! {
            suppliers,
            receipt_verification_mode => settings.receipt_verification_mode,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BloodReceiptInput>,
) -> laravel::Result<Redirect> {
    let Some(received_at) = parse_datetime_input(&input.received_at, false) else {
        invalid!(received_at => "Format tanggal & jam penerimaan tidak valid.");
    };

    let supplier = Supplier::find_or_fail(input.supplier_uuid).await?;
    let settings = SystemSetting::current().await?;

    let received_date = received_at.in_tz("UTC")?.date();
    let (retention_days, return_due_date) = resolve_return_policy(
        input.supply_scheme,
        &supplier,
        received_date,
        input.retention_days,
        input.return_due_date,
    );

    if let Some(due_date) = return_due_date
        && due_date < received_date
    {
        invalid!(return_due_date => "Tanggal jatuh tempo retur tidak boleh lebih awal dari tanggal diterima.");
    }

    let now = laravel::now().timestamp();
    let (status, verified_by, verified_at) = match (settings.receipt_verification_mode, input.transport_condition) {
        (crate::models::ReceiptVerificationMode::DirectAvailable, condition)
            if condition != TransportCondition::Compromised =>
        {
            (BloodReceiptStatus::Verified, Some(user.id), Some(now))
        }
        _ => (BloodReceiptStatus::Draft, None, None),
    };

    let receipt = create!(BloodReceipt {
        receipt_number: generate_receipt_number(),
        retention_days,
        return_due_date,
        received_at,
        received_by: user.id,
        verified_by,
        verified_at,
        status,
        ..input
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Penerimaan darah \"{}\" berhasil dicatat.", receipt.receipt_number),
    )?;

    Ok(redirect!(show, &receipt))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut blood_receipt: BloodReceipt) -> laravel::Result<Page> {
    user.authorize(BloodReceiptPolicy::view, &blood_receipt).await?;

    blood_receipt
        .load((
            BloodReceipt::supplier,
            BloodReceipt::receiver,
            BloodReceipt::verifier,
            BloodReceipt::blood_units.query(|query| {
                query
                    .with((BloodUnit::blood_component, BloodUnit::storage))
                    .order_by(BloodUnit::created_at.desc())
                    .order_by(BloodUnit::id.desc())
            }),
        ))
        .await?;

    let settings = SystemSetting::current().await?;

    Ok(inertia::render(
        "blood-receipts/Show",
        props! {
            receipt => blood_receipt,
            receipt_verification_mode => settings.receipt_verification_mode,
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, blood_receipt: BloodReceipt) -> laravel::Result<Response> {
    user.authorize(BloodReceiptPolicy::update, &blood_receipt).await?;

    if blood_receipt.status != BloodReceiptStatus::Draft {
        inertia::flash(
            "error",
            "Penerimaan yang sudah diverifikasi atau ditolak tidak dapat diubah.",
        )?;
        return Ok(redirect!(show, &blood_receipt).into_response());
    }

    let suppliers = supplier_options().await?;

    Ok(inertia::render(
        "blood-receipts/Edit",
        props! {
            receipt => blood_receipt,
            suppliers,
        },
    )
    .into_response())
}

pub async fn update(blood_receipt: BloodReceipt, Valid(input): Valid<BloodReceiptInput>) -> laravel::Result<Redirect> {
    let Some(received_at) = parse_datetime_input(&input.received_at, false) else {
        invalid!(received_at => "Format tanggal & jam penerimaan tidak valid.");
    };

    let updated_receipt = db::transaction(async |_| {
        db::table("blood_receipts")
            .filter(col("id").eq(blood_receipt.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut locked_receipt = BloodReceipt::find_or_fail(blood_receipt.id).await?;
        if locked_receipt.status != BloodReceiptStatus::Draft {
            invalid!(status => "Hanya dokumen penerimaan berstatus Draft yang dapat diubah.");
        }

        let supplier = Supplier::find_or_fail(input.supplier_uuid).await?;
        let received_date = received_at.in_tz("UTC")?.date();
        let (retention_days, return_due_date) = resolve_return_policy(
            input.supply_scheme,
            &supplier,
            received_date,
            input.retention_days,
            input.return_due_date,
        );

        if let Some(due_date) = return_due_date
            && due_date < received_date
        {
            invalid!(return_due_date => "Tanggal jatuh tempo retur tidak boleh lebih awal dari tanggal diterima.");
        }

        update!(locked_receipt {
            retention_days,
            return_due_date,
            received_at,
            ..input
        })
        .await?;

        Ok::<BloodReceipt, laravel::Error>(locked_receipt)
    })
    .await?;

    inertia::flash(
        "toast",
        format!(
            "Penerimaan darah \"{}\" berhasil diperbarui.",
            updated_receipt.receipt_number
        ),
    )?;

    Ok(redirect!(show, &updated_receipt))
}

enum DestroyReceiptOutcome {
    Deleted(String),
    NotDraft,
    HasUnits(u64),
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    blood_receipt: BloodReceipt,
) -> laravel::Result<Redirect> {
    user.authorize(BloodReceiptPolicy::delete, &blood_receipt).await?;

    let outcome = db::transaction(async |_| {
        db::table("blood_receipts")
            .filter(col("id").eq(blood_receipt.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let locked_receipt = BloodReceipt::find_or_fail(blood_receipt.id).await?;
        if locked_receipt.status != BloodReceiptStatus::Draft {
            return Ok::<DestroyReceiptOutcome, laravel::Error>(DestroyReceiptOutcome::NotDraft);
        }

        let units_count = locked_receipt.blood_units().count().await?;
        if units_count > 0 {
            return Ok(DestroyReceiptOutcome::HasUnits(units_count));
        }

        let number = locked_receipt.receipt_number.clone();
        locked_receipt.delete().await?;
        Ok(DestroyReceiptOutcome::Deleted(number))
    })
    .await?;

    match outcome {
        DestroyReceiptOutcome::NotDraft => {
            inertia::flash(
                "error",
                "Penerimaan yang sudah diverifikasi atau ditolak tidak dapat dihapus.",
            )?;
            Ok(Redirect::back())
        }
        DestroyReceiptOutcome::HasUnits(units_count) => {
            inertia::flash(
                "error",
                format!("Penerimaan tidak dapat dihapus karena masih memiliki {units_count} kantong darah terkait."),
            )?;
            Ok(Redirect::back())
        }
        DestroyReceiptOutcome::Deleted(number) => {
            inertia::flash("toast", format!("Draft penerimaan \"{number}\" berhasil dihapus."))?;
            Ok(redirect!(index))
        }
    }
}
