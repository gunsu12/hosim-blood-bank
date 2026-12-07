use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{StorageType, User};

#[model]
pub struct BloodComponent {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub isbt_code: Option<String>,
    pub required_storage_type: StorageType,
    pub min_temp_c: Decimal,
    pub max_temp_c: Decimal,
    pub default_shelf_life_days: i32,
    pub default_volume_ml: Option<i32>,
    #[default]
    pub min_stock_threshold: i32,
    #[default]
    pub is_returnable: bool,
    #[default]
    pub is_active: bool,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct BloodComponentPolicy;

#[policy]
impl BloodComponentPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_components.view").await
    }

    pub async fn view(user: &User, _component: &BloodComponent) -> laravel::Result<bool> {
        user.has_permission("blood_components.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("blood_components.create").await
    }

    pub async fn update(user: &User, _component: &BloodComponent) -> laravel::Result<bool> {
        user.has_permission("blood_components.update").await
    }

    pub async fn delete(user: &User, _component: &BloodComponent) -> laravel::Result<bool> {
        user.has_permission("blood_components.delete").await
    }
}

#[factory(BloodComponent)]
pub struct BloodComponentFactory;

impl BloodComponentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BloodComponent> {
        let suffix = fake.unique().number(100..=999);
        create!(BloodComponent {
            code: format!("CMP_{suffix}"),
            name: format!("Komponen Darah {suffix}"),
            isbt_code: None::<String>,
            required_storage_type: StorageType::Chiller,
            min_temp_c: Decimal::from(2),
            max_temp_c: Decimal::from(6),
            default_shelf_life_days: 35,
            default_volume_ml: Some(250),
            min_stock_threshold: 5,
            is_returnable: true,
            is_active: true,
            description: Some(fake.sentence()),
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|component, _| component.is_active(false))
    }

    pub fn non_returnable(self) -> Self {
        self.state(|component, _| component.is_returnable(false))
    }
}
