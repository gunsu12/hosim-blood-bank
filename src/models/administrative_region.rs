use std::collections::HashMap;

use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RegionLevel {
    Province,
    City,
    District,
    Village,
}

#[model]
pub struct AdministrativeRegion {
    #[key]
    pub code: String,
    pub kemendagri_code: String,
    pub parent_code: Option<String>,
    pub level: RegionLevel,
    pub name: String,
    pub postal_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize)]
pub struct RegionHierarchy {
    pub province: Option<AdministrativeRegion>,
    pub city: Option<AdministrativeRegion>,
    pub district: Option<AdministrativeRegion>,
    pub village: Option<AdministrativeRegion>,
}

#[derive(Clone, Debug)]
pub struct ValidatedRegionHierarchy {
    pub province: AdministrativeRegion,
    pub city: AdministrativeRegion,
    pub district: AdministrativeRegion,
    pub village: AdministrativeRegion,
}

impl ValidatedRegionHierarchy {
    pub fn location_summary(&self) -> String {
        format!(
            "{}, {}, {}, {}",
            self.village.name, self.district.name, self.city.name, self.province.name
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HierarchyError {
    InvalidProvince,
    InvalidCity,
    InvalidDistrict,
    InvalidVillage,
}

impl AdministrativeRegion {
    pub fn normalize_code(raw: &str) -> String {
        raw.trim().replace('.', "")
    }

    pub fn infer_level_and_parent(code: &str) -> Option<(RegionLevel, Option<String>)> {
        if !code.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        match code.len() {
            2 => Some((RegionLevel::Province, None)),
            4 => Some((RegionLevel::City, Some(code[..2].to_owned()))),
            6 => Some((RegionLevel::District, Some(code[..4].to_owned()))),
            10 => Some((RegionLevel::Village, Some(code[..6].to_owned()))),
            _ => None,
        }
    }

    pub async fn provinces() -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::level.eq(RegionLevel::Province))
            .order_by(Self::name)
            .get()
            .await
    }

    pub async fn children_of(parent_code: &str) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::parent_code.eq(parent_code))
            .order_by(Self::name)
            .get()
            .await
    }

    pub async fn validate_hierarchy(
        province_code: &str,
        city_code: &str,
        district_code: &str,
        village_code: &str,
    ) -> laravel::Result<Result<ValidatedRegionHierarchy, HierarchyError>> {
        let mut by_code: HashMap<String, Self> = Self::find_many([
            province_code.to_owned(),
            city_code.to_owned(),
            district_code.to_owned(),
            village_code.to_owned(),
        ])
        .await?
        .into_iter()
        .map(|region| (region.code.clone(), region))
        .collect();

        let Some(province) = by_code
            .remove(province_code)
            .filter(|r| r.level == RegionLevel::Province)
        else {
            return Ok(Err(HierarchyError::InvalidProvince));
        };

        let Some(city) = by_code
            .remove(city_code)
            .filter(|r| r.level == RegionLevel::City && r.parent_code.as_deref() == Some(province_code))
        else {
            return Ok(Err(HierarchyError::InvalidCity));
        };

        let Some(district) = by_code
            .remove(district_code)
            .filter(|r| r.level == RegionLevel::District && r.parent_code.as_deref() == Some(city_code))
        else {
            return Ok(Err(HierarchyError::InvalidDistrict));
        };

        let Some(village) = by_code
            .remove(village_code)
            .filter(|r| r.level == RegionLevel::Village && r.parent_code.as_deref() == Some(district_code))
        else {
            return Ok(Err(HierarchyError::InvalidVillage));
        };

        Ok(Ok(ValidatedRegionHierarchy {
            province,
            city,
            district,
            village,
        }))
    }

    pub async fn resolve_optional(
        province_code: Option<&str>,
        city_code: Option<&str>,
        district_code: Option<&str>,
        village_code: Option<&str>,
    ) -> laravel::Result<RegionHierarchy> {
        let codes: Vec<String> = [province_code, city_code, district_code, village_code]
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect();

        if codes.is_empty() {
            return Ok(RegionHierarchy {
                province: None,
                city: None,
                district: None,
                village: None,
            });
        }

        let mut by_code: HashMap<String, Self> = Self::find_many(codes)
            .await?
            .into_iter()
            .map(|region| (region.code.clone(), region))
            .collect();

        Ok(RegionHierarchy {
            province: province_code.and_then(|code| by_code.remove(code)),
            city: city_code.and_then(|code| by_code.remove(code)),
            district: district_code.and_then(|code| by_code.remove(code)),
            village: village_code.and_then(|code| by_code.remove(code)),
        })
    }
}

pub struct AdministrativeRegionPolicy;

#[policy]
impl AdministrativeRegionPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_any_permission(&["suppliers.view", "suppliers.create", "suppliers.update"])
            .await
    }
}

#[factory(AdministrativeRegion)]
pub struct AdministrativeRegionFactory;

impl AdministrativeRegionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdministrativeRegion> {
        let code = format!("{:02}", fake.unique().number(10..=99));

        create!(AdministrativeRegion {
            code: code.clone(),
            kemendagri_code: code,
            parent_code: None::<String>,
            level: RegionLevel::Province,
            name: format!("Provinsi {}", fake.city()),
            postal_code: None::<String>,
        })
    }
}
