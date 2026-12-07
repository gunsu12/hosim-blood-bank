use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{BloodComponent, BloodReceipt, BloodUnitMovement, Storage, Supplier, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum AboGroup {
    A,
    B,
    Ab,
    #[default]
    O,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Rhesus {
    #[default]
    Positive,
    Negative,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BagType {
    Single,
    #[default]
    Double,
    Triple,
    Quadruple,
    Apheresis,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Anticoagulant {
    Cpd,
    #[default]
    Cpda1,
    CpdSagm,
    Acd,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ImltdStatus {
    #[default]
    NonReactive,
    Pending,
    Reactive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PhysicalCheckStatus {
    #[default]
    Pass,
    Leak,
    Hemolysis,
    Clot,
    Discolored,
    OtherDefect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BloodUnitStatus {
    #[default]
    Quarantined,
    Available,
    Reserved,
    ReturnScheduled,
    ReturnedToSupplier,
    Issued,
    Transfused,
    Expired,
    Discarded,
}

impl BloodUnitStatus {
    pub const ACTIVE_STORAGE_STATUSES: &[Self] = &[
        Self::Quarantined,
        Self::Available,
        Self::Reserved,
        Self::ReturnScheduled,
    ];

    pub fn is_in_storage(self) -> bool {
        matches!(
            self,
            Self::Quarantined | Self::Available | Self::Reserved | Self::ReturnScheduled | Self::Expired
        )
    }

    pub fn can_transition_to(self, target: Self) -> bool {
        if self == target {
            return false;
        }

        match self {
            Self::Quarantined => matches!(target, Self::Available | Self::Discarded | Self::ReturnedToSupplier),
            Self::Available => matches!(
                target,
                Self::Reserved | Self::ReturnScheduled | Self::Quarantined | Self::Expired
            ),
            Self::Reserved => matches!(target, Self::Available | Self::Issued | Self::Quarantined),
            Self::ReturnScheduled => matches!(target, Self::Available | Self::ReturnedToSupplier),
            Self::Issued => matches!(
                target,
                Self::Transfused | Self::Available | Self::Quarantined | Self::Discarded
            ),
            Self::Expired => matches!(target, Self::Discarded),
            Self::ReturnedToSupplier | Self::Transfused | Self::Discarded => false,
        }
    }

    pub fn allowed_manual_targets(self) -> Vec<Self> {
        match self {
            Self::Quarantined => vec![Self::Available, Self::Discarded],
            Self::Available => vec![Self::Quarantined, Self::Expired],
            Self::Reserved => vec![Self::Available, Self::Quarantined],
            Self::ReturnScheduled => vec![Self::Available],
            Self::Issued => vec![Self::Transfused, Self::Available, Self::Quarantined, Self::Discarded],
            Self::Expired => vec![Self::Discarded],
            Self::ReturnedToSupplier | Self::Transfused | Self::Discarded => vec![],
        }
    }
}

#[model]
pub struct BloodUnit {
    pub id: Uuid,
    pub bag_number: String,
    #[default]
    pub division_code: String,
    pub tube_number: Option<String>,
    pub isbt_product_code: Option<String>,
    pub parent_unit_id: Option<Uuid>,
    pub supplier_uuid: Uuid,
    pub blood_receipt_id: Option<Uuid>,
    pub blood_component_id: Uuid,
    pub storage_id: Option<Uuid>,
    pub shelf_position: Option<String>,
    pub abo_group: AboGroup,
    pub rhesus: Rhesus,
    pub volume_ml: i32,
    #[default]
    pub bag_type: BagType,
    #[default]
    pub anticoagulant: Anticoagulant,
    pub special_attributes: Option<String>,
    pub collected_at: Timestamp,
    pub processed_at: Option<Timestamp>,
    pub received_at: Timestamp,
    pub return_due_date: Option<Date>,
    pub expires_at: Timestamp,
    #[default]
    pub imltd_status: ImltdStatus,
    #[default]
    pub physical_check_status: PhysicalCheckStatus,
    #[default]
    pub blood_group_confirmed: bool,
    #[default]
    pub cold_chain_compromised: bool,
    #[default]
    pub status: BloodUnitStatus,
    pub status_reason: Option<String>,
    pub created_by: u64,
    pub updated_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "supplier_uuid", owner_key = "uuid")]
    pub supplier: BelongsTo<Supplier>,
    #[belongs_to(foreign_key = "blood_receipt_id")]
    pub blood_receipt: BelongsTo<Option<BloodReceipt>>,
    #[belongs_to(foreign_key = "blood_component_id")]
    pub blood_component: BelongsTo<BloodComponent>,
    #[belongs_to(foreign_key = "storage_id")]
    pub storage: BelongsTo<Option<Storage>>,
    #[belongs_to(foreign_key = "created_by", owner_key = "id")]
    pub creator: BelongsTo<User>,
    #[has_many(foreign_key = "blood_unit_id")]
    pub movements: HasMany<BloodUnitMovement>,
}

pub struct BloodUnitPolicy;

#[policy]
impl BloodUnitPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_units.view").await
    }

    pub async fn view(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_units.create").await
    }

    pub async fn update(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.update").await
    }

    pub async fn update_status(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_any_permission(&["blood_units.update", "blood_units.quarantine", "blood_units.discard"])
            .await
    }

    pub async fn move_storage(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.move").await
    }

    pub async fn quarantine(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.quarantine").await
    }

    pub async fn discard(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.discard").await
    }

    pub async fn delete(user: &User, _unit: &BloodUnit) -> laravel::Result<bool> {
        user.has_permission("blood_units.discard").await
    }
}

#[factory(BloodUnit)]
pub struct BloodUnitFactory;

impl BloodUnitFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BloodUnit> {
        let now = laravel::now();
        let collected_at = now.checked_sub(2.days()).expect("valid past timestamp").timestamp();
        let expires_at = now.checked_add(33.days()).expect("valid future timestamp").timestamp();
        let num = fake.unique().number(100_000..=999_999);

        create!(BloodUnit {
            bag_number: format!("BAG-{num}"),
            division_code: "00",
            tube_number: Some(format!("SEG-{num}")),
            isbt_product_code: None::<String>,
            parent_unit_id: None::<Uuid>,
            supplier: Supplier::factory(),
            blood_receipt_id: None::<Uuid>,
            blood_component: BloodComponent::factory(),
            storage: Storage::factory(),
            shelf_position: Some("Rak 1 - A1".to_owned()),
            abo_group: AboGroup::O,
            rhesus: Rhesus::Positive,
            volume_ml: 250,
            bag_type: BagType::Double,
            anticoagulant: Anticoagulant::Cpda1,
            special_attributes: None::<String>,
            collected_at,
            processed_at: None::<Timestamp>,
            received_at: now.timestamp(),
            return_due_date: None::<Date>,
            expires_at,
            imltd_status: ImltdStatus::NonReactive,
            physical_check_status: PhysicalCheckStatus::Pass,
            blood_group_confirmed: true,
            cold_chain_compromised: false,
            status: BloodUnitStatus::Available,
            status_reason: None::<String>,
            creator: User::factory(),
            updated_by: None::<u64>,
        })
    }

    pub fn quarantined(self) -> Self {
        self.state(|unit, _| unit.status(BloodUnitStatus::Quarantined))
    }
}
