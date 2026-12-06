use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::Timestamp;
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

#[model]
pub struct Storage {
    pub id: Uuid,
    pub location_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[column("type")]
    #[serde(rename = "type")]
    pub storage_type: StorageType,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub location: BelongsTo<Location>,
}

pub struct StoragePolicy;

#[policy]
impl StoragePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _storage: &Storage) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _storage: &Storage) -> bool {
        true
    }

    pub fn delete(_user: &User, _storage: &Storage) -> bool {
        true
    }
}

#[factory(Storage)]
pub struct StorageFactory;

impl StorageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Storage> {
        create!(Storage {
            location: Location::factory(),
            name: format!("Unit {}", fake.word()),
            description: Some(fake.sentence()),
            storage_type: StorageType::Chiller,
        })
    }

    pub fn minimal(self) -> Self {
        self.state(|storage, _| storage.description(None::<String>))
    }
}
