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
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("locations.view").await
    }

    pub async fn view(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("locations.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("locations.create").await
    }

    pub async fn update(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("locations.update").await
    }

    pub async fn delete(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("locations.delete").await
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
