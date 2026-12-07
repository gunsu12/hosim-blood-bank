use laravel::auth::policy;
use laravel::model::{create, model};
use laravel::prelude::Enum;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptVerificationMode {
    DirectAvailable,
    #[default]
    TwoStepVerification,
}

#[model]
pub struct SystemSetting {
    pub id: Uuid,
    #[default]
    pub key: String,
    #[default]
    pub receipt_verification_mode: ReceiptVerificationMode,
    #[default]
    pub return_due_warning_days: i32,
    #[default]
    pub expiry_warning_days: i32,
    #[default]
    pub default_min_stock_threshold: i32,
    #[default]
    pub enforce_storage_component_match: bool,
    #[default]
    pub enforce_storage_capacity: bool,
    #[default]
    pub max_room_temp_return_minutes: i32,
    pub updated_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SystemSetting {
    pub const DEFAULT_KEY: &str = "default";

    pub async fn current() -> laravel::Result<Self> {
        if let Some(setting) = Self::query().filter(Self::key.eq(Self::DEFAULT_KEY)).first().await? {
            return Ok(setting);
        }

        match create!(SystemSetting { key: Self::DEFAULT_KEY }).await {
            Ok(setting) => Ok(setting),
            Err(err) => match Self::query().filter(Self::key.eq(Self::DEFAULT_KEY)).first().await? {
                Some(setting) => Ok(setting),
                None => Err(err),
            },
        }
    }
}

pub struct SystemSettingPolicy;

#[policy]
impl SystemSettingPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.has_permission("settings.view").await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        user.has_permission("settings.update").await
    }
}
