use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{AdministrativeRegion, AdministrativeRegionPolicy, RegionLevel, User};

#[laravel::query]
pub struct RegionQuery {
    pub level: Option<RegionLevel>,
    #[validate(digits_between(2, 6))]
    pub parent_code: Option<String>,
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[derive(Serialize)]
pub struct RegionOption {
    pub code: String,
    pub kemendagri_code: String,
    pub parent_code: Option<String>,
    pub level: RegionLevel,
    pub name: String,
    pub postal_code: Option<String>,
}

impl From<AdministrativeRegion> for RegionOption {
    fn from(region: AdministrativeRegion) -> Self {
        Self {
            code: region.code,
            kemendagri_code: region.kemendagri_code,
            parent_code: region.parent_code,
            level: region.level,
            name: region.name,
            postal_code: region.postal_code,
        }
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<RegionQuery>,
) -> laravel::Result<Json<Vec<RegionOption>>> {
    user.authorize(AdministrativeRegionPolicy::view_any, ()).await?;

    let builder = match query.parent_code.as_deref() {
        Some(parent_code) => AdministrativeRegion::query().filter(AdministrativeRegion::parent_code.eq(parent_code)),
        None => AdministrativeRegion::query()
            .filter(AdministrativeRegion::level.eq(query.level.unwrap_or(RegionLevel::Province))),
    };

    let regions =
        builder
            .filter(query.search.as_deref().map(|search| {
                AdministrativeRegion::name.contains(search) | AdministrativeRegion::code.starts_with(search)
            }))
            .order_by(AdministrativeRegion::name)
            .limit(500)
            .get()
            .await?;

    Ok(Json(regions.into_iter().map(RegionOption::from).collect()))
}
