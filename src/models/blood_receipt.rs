use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{BloodUnit, Supplier, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SupplyScheme {
    #[default]
    Dropping,
    PatientRequest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransportCondition {
    #[default]
    Good,
    Warning,
    Compromised,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BloodReceiptStatus {
    #[default]
    Draft,
    Verified,
    Rejected,
}

#[model]
pub struct BloodReceipt {
    pub id: Uuid,
    pub receipt_number: String,
    pub delivery_note_number: Option<String>,
    pub supplier_uuid: Uuid,
    #[default]
    pub supply_scheme: SupplyScheme,
    pub retention_days: Option<i32>,
    pub return_due_date: Option<Date>,
    pub received_at: Timestamp,
    pub arrival_temp_c: Option<Decimal>,
    #[default]
    pub transport_condition: TransportCondition,
    pub delivered_by: Option<String>,
    pub received_by: u64,
    pub verified_by: Option<u64>,
    pub verified_at: Option<Timestamp>,
    #[default]
    pub status: BloodReceiptStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "supplier_uuid", owner_key = "uuid")]
    pub supplier: BelongsTo<Supplier>,
    #[belongs_to(foreign_key = "received_by", owner_key = "id")]
    pub receiver: BelongsTo<User>,
    #[belongs_to(foreign_key = "verified_by", owner_key = "id")]
    pub verifier: BelongsTo<Option<User>>,
    #[has_many(foreign_key = "blood_receipt_id")]
    pub blood_units: HasMany<BloodUnit>,
}

pub struct BloodReceiptPolicy;

#[policy]
impl BloodReceiptPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.view").await
    }

    pub async fn view(user: &User, _receipt: &BloodReceipt) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.create").await
    }

    pub async fn update(user: &User, _receipt: &BloodReceipt) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.update").await
    }

    pub async fn verify(user: &User, _receipt: &BloodReceipt) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.verify").await
    }

    pub async fn delete(user: &User, _receipt: &BloodReceipt) -> laravel::Result<bool> {
        user.has_permission("blood_receipts.update").await
    }
}

#[factory(BloodReceipt)]
pub struct BloodReceiptFactory;

impl BloodReceiptFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BloodReceipt> {
        let now = laravel::now().timestamp();
        let num = fake.unique().number(1000..=9999);
        create!(BloodReceipt {
            receipt_number: format!("RCV-202612-{num}"),
            delivery_note_number: Some(format!("SJ-PMI-{num}")),
            supplier: Supplier::factory(),
            supply_scheme: SupplyScheme::Dropping,
            retention_days: Some(7),
            return_due_date: None::<Date>,
            received_at: now,
            arrival_temp_c: Some(Decimal::from(4)),
            transport_condition: TransportCondition::Good,
            delivered_by: Some(fake.name()),
            receiver: User::factory(),
            verified_by: None::<u64>,
            verified_at: None::<Timestamp>,
            status: BloodReceiptStatus::Draft,
            notes: None::<String>,
        })
    }

    pub fn verified(self) -> Self {
        self.state(|receipt, _| receipt.status(BloodReceiptStatus::Verified).verified_at(laravel::now()))
    }
}
