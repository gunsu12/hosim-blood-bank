use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{BloodUnit, BloodUnitStatus, Storage, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BloodUnitMovementType {
    Receive,
    ReleaseToAvailable,
    MoveStorage,
    Reserve,
    ReleaseReservation,
    ScheduleReturn,
    CancelReturn,
    ReturnToSupplier,
    Issue,
    ReturnFromWard,
    Transfused,
    Quarantine,
    Expire,
    Discard,
}

#[model]
pub struct BloodUnitMovement {
    pub id: Uuid,
    pub blood_unit_id: Uuid,
    pub action_type: BloodUnitMovementType,
    pub from_storage_id: Option<Uuid>,
    pub to_storage_id: Option<Uuid>,
    pub from_status: Option<BloodUnitStatus>,
    pub to_status: BloodUnitStatus,
    pub actor_id: u64,
    pub reason: Option<String>,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "blood_unit_id")]
    pub blood_unit: BelongsTo<BloodUnit>,
    #[belongs_to(foreign_key = "from_storage_id")]
    pub from_storage: BelongsTo<Option<Storage>>,
    #[belongs_to(foreign_key = "to_storage_id")]
    pub to_storage: BelongsTo<Option<Storage>>,
    #[belongs_to(foreign_key = "actor_id", owner_key = "id")]
    pub actor: BelongsTo<User>,
}
