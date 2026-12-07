use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::models::{ReceiptVerificationMode, SystemSetting, SystemSettingPolicy, User};

#[derive(Serialize)]
struct SettingUpdater {
    id: u64,
    name: String,
    email: String,
}

#[laravel::input(fills = SystemSetting)]
pub struct SystemSettingInput {
    #[validate(required)]
    pub receipt_verification_mode: ReceiptVerificationMode,
    #[validate(required, min_value(0), max_value(60))]
    pub return_due_warning_days: i32,
    #[validate(required, min_value(0), max_value(90))]
    pub expiry_warning_days: i32,
    #[validate(required, min_value(0), max_value(1000))]
    pub default_min_stock_threshold: i32,
    #[serde(default)]
    pub enforce_storage_component_match: bool,
    #[serde(default)]
    pub enforce_storage_capacity: bool,
    #[validate(required, min_value(5), max_value(240))]
    pub max_room_temp_return_minutes: i32,
}

impl ValidatesRequest for SystemSettingInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authorize(SystemSettingPolicy::update, ()).await?;

        Ok(true)
    }
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SystemSettingPolicy::view, ()).await?;

    let setting = SystemSetting::current().await?;
    let updated_by_user = match setting.updated_by {
        Some(user_id) => User::find(user_id).await?.map(|updater| SettingUpdater {
            id: updater.id,
            name: updater.name,
            email: updater.email,
        }),
        None => None,
    };

    Ok(inertia::render("settings/Edit", props! { setting, updated_by_user }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SystemSettingInput>,
) -> laravel::Result<Redirect> {
    let current = SystemSetting::current().await?;

    db::transaction(async |_| {
        db::table("system_settings")
            .filter(col("id").eq(current.id))
            .lock_for_update()
            .value::<Uuid>("id")
            .await?
            .or_abort(404)?;

        let mut setting = SystemSetting::find_or_fail(current.id).await?;
        update!(setting {
            updated_by: Some(user.id),
            ..input
        })
        .await?;

        Ok::<(), laravel::Error>(())
    })
    .await?;

    inertia::flash("toast", "Pengaturan sistem BDRS berhasil diperbarui.")?;

    Ok(redirect!(edit))
}
