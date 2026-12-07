use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{Location, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StorageType {
    Chiller,
    CoolBox,
    Freezer,
    PlateletAgitator,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StorageStatus {
    #[default]
    Active,
    Maintenance,
    OutOfService,
}

#[model]
pub struct Storage {
    pub id: Uuid,
    pub location_id: Uuid,
    pub code: Option<String>,
    pub name: String,
    pub description: Option<String>,
    #[column("type")]
    #[serde(rename = "type")]
    pub storage_type: StorageType,
    pub capacity: Option<i32>,
    pub min_temp_c: Option<Decimal>,
    pub max_temp_c: Option<Decimal>,
    #[default]
    pub status: StorageStatus,
    pub last_calibrated_at: Option<Date>,
    pub next_calibration_at: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub location: BelongsTo<Location>,
}

pub struct StoragePolicy;

#[policy]
impl StoragePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("storages.view").await
    }

    pub async fn view(user: &User, _storage: &Storage) -> laravel::Result<bool> {
        user.has_permission("storages.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("storages.create").await
    }

    pub async fn update(user: &User, _storage: &Storage) -> laravel::Result<bool> {
        user.has_permission("storages.update").await
    }

    pub async fn delete(user: &User, _storage: &Storage) -> laravel::Result<bool> {
        user.has_permission("storages.delete").await
    }
}

#[factory(Storage)]
pub struct StorageFactory;

impl StorageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Storage> {
        create!(Storage {
            location: Location::factory(),
            code: None::<String>,
            name: format!("Unit {}", fake.word()),
            description: Some(fake.sentence()),
            storage_type: StorageType::Chiller,
            capacity: Some(120),
            min_temp_c: Some(Decimal::from(2)),
            max_temp_c: Some(Decimal::from(6)),
            status: StorageStatus::Active,
            last_calibrated_at: None::<Date>,
            next_calibration_at: None::<Date>,
        })
    }

    pub fn minimal(self) -> Self {
        self.state(|storage, _| {
            storage
                .code(None::<String>)
                .description(None::<String>)
                .capacity(None::<i32>)
                .min_temp_c(None::<Decimal>)
                .max_temp_c(None::<Decimal>)
                .last_calibrated_at(None::<Date>)
                .next_calibration_at(None::<Date>)
        })
    }
}
