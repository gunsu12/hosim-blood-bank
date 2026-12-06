use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Storage, User};

#[model]
pub struct Location {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub storages: HasMany<Storage>,
}

pub struct LocationPolicy;

#[policy]
impl LocationPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _location: &Location) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _location: &Location) -> bool {
        true
    }

    pub fn delete(_user: &User, _location: &Location) -> bool {
        true
    }
}

#[factory(Location)]
pub struct LocationFactory;

impl LocationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Location> {
        create!(Location {
            name: format!("Ruang {}", fake.word()),
            description: Some(fake.sentence()),
        })
    }

    pub fn minimal(self) -> Self {
        self.state(|location, _| location.description(None::<String>))
    }
}
