use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Role;

#[model]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub module: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        let slug = format!(
            "module_{}.action_{}",
            fake.unique().number(1..=9999),
            fake.unique().number(1..=9999)
        );

        create!(Permission {
            name: format!("Izin {}", fake.word()),
            slug,
            module: "general".to_owned(),
            description: Some(fake.sentence()),
        })
    }
}
