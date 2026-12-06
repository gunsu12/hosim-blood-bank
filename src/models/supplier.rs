use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Supplier {
    #[key]
    pub uuid: Uuid,
    pub name: String,
    pub location: String,
    pub province_code: Option<String>,
    pub city_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub postal_code: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub call_center: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub latitude: Option<String>,
    pub longitude: Option<String>,
    pub addresses: String,
    pub contact_person: Option<String>,
    #[default]
    pub is_active: bool,
    pub pks_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct SupplierPolicy;

#[policy]
impl SupplierPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("suppliers.view").await
    }

    pub async fn view(user: &User, _supplier: &Supplier) -> laravel::Result<bool> {
        user.has_permission("suppliers.view").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("suppliers.create").await
    }

    pub async fn update(user: &User, _supplier: &Supplier) -> laravel::Result<bool> {
        user.has_permission("suppliers.update").await
    }

    pub async fn delete(user: &User, _supplier: &Supplier) -> laravel::Result<bool> {
        user.has_permission("suppliers.delete").await
    }
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            name: format!("UTD PMI {}", fake.city()),
            location: fake.city(),
            province_code: None::<String>,
            city_code: None::<String>,
            district_code: None::<String>,
            village_code: None::<String>,
            postal_code: None::<String>,
            rt: None::<String>,
            rw: None::<String>,
            call_center: Some(fake.phone_number()),
            whatsapp: Some(fake.phone_number()),
            email: Some(fake.unique().email()),
            website: Some(fake.url()),
            latitude: Some("-6.200000".to_owned()),
            longitude: Some("106.816666".to_owned()),
            addresses: fake.street_address(),
            contact_person: Some(fake.name()),
            is_active: true,
            pks_number: Some(format!("PKS/{}/2026", fake.number(100..=999))),
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|supplier, _| supplier.is_active(false).pks_number(None::<String>))
    }

    pub fn minimal(self) -> Self {
        self.state(|supplier, _| {
            supplier
                .call_center(None::<String>)
                .whatsapp(None::<String>)
                .email(None::<String>)
                .website(None::<String>)
                .latitude(None::<String>)
                .longitude(None::<String>)
                .contact_person(None::<String>)
                .is_active(false)
                .pks_number(None::<String>)
        })
    }
}
