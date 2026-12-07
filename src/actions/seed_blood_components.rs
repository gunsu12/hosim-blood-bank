use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::models::{BloodComponent, StorageType};

struct BloodComponentSpec {
    code: &'static str,
    name: &'static str,
    isbt_code: Option<&'static str>,
    required_storage_type: StorageType,
    min_temp_c: i32,
    max_temp_c: i32,
    default_shelf_life_days: i32,
    default_volume_ml: i32,
    min_stock_threshold: i32,
    is_returnable: bool,
    description: &'static str,
}

const DEFAULT_BLOOD_COMPONENTS: &[BloodComponentSpec] = &[
    BloodComponentSpec {
        code: "WB",
        name: "Whole Blood (Darah Lengkap)",
        isbt_code: Some("E0001"),
        required_storage_type: StorageType::Chiller,
        min_temp_c: 2,
        max_temp_c: 6,
        default_shelf_life_days: 35,
        default_volume_ml: 350,
        min_stock_threshold: 5,
        is_returnable: true,
        description: "Darah lengkap dengan antikoagulan CPDA-1 untuk transfusi utuh atau pengolahan komponen.",
    },
    BloodComponentSpec {
        code: "PRC",
        name: "Packed Red Cells (Sel Darah Merah Pekat)",
        isbt_code: Some("E0325"),
        required_storage_type: StorageType::Chiller,
        min_temp_c: 2,
        max_temp_c: 6,
        default_shelf_life_days: 35,
        default_volume_ml: 250,
        min_stock_threshold: 10,
        is_returnable: true,
        description: "Sel darah merah pekat standar untuk anemia akut maupun kronis.",
    },
    BloodComponentSpec {
        code: "PRC_LD",
        name: "Packed Red Cells Leukodepleted",
        isbt_code: Some("E0750"),
        required_storage_type: StorageType::Chiller,
        min_temp_c: 2,
        max_temp_c: 6,
        default_shelf_life_days: 42,
        default_volume_ml: 250,
        min_stock_threshold: 5,
        is_returnable: true,
        description: "PRC dengan pengurangan leukosit (SAGM) guna menekan risiko reaksi transfusi non-hemolitik.",
    },
    BloodComponentSpec {
        code: "TC",
        name: "Thrombocyte Concentrate (Konsentrat Trombosit)",
        isbt_code: Some("E2925"),
        required_storage_type: StorageType::PlateletAgitator,
        min_temp_c: 20,
        max_temp_c: 24,
        default_shelf_life_days: 5,
        default_volume_ml: 50,
        min_stock_threshold: 5,
        is_returnable: false,
        description: "Konsentrat trombosit yang wajib disimpan pada agitator dengan pengocokan kontinyu.",
    },
    BloodComponentSpec {
        code: "FFP",
        name: "Fresh Frozen Plasma (Plasma Segar Beku)",
        isbt_code: Some("E4735"),
        required_storage_type: StorageType::Freezer,
        min_temp_c: -30,
        max_temp_c: -18,
        default_shelf_life_days: 365,
        default_volume_ml: 200,
        min_stock_threshold: 5,
        is_returnable: true,
        description: "Plasma segar beku berisi faktor koagulasi labil maupun stabil.",
    },
    BloodComponentSpec {
        code: "CRYO",
        name: "Cryoprecipitate / AHF",
        isbt_code: Some("E4490"),
        required_storage_type: StorageType::Freezer,
        min_temp_c: -30,
        max_temp_c: -18,
        default_shelf_life_days: 365,
        default_volume_ml: 30,
        min_stock_threshold: 5,
        is_returnable: false,
        description: "Kriopresipitat kaya Faktor VIII, fibrinogen, dan faktor von Willebrand.",
    },
    BloodComponentSpec {
        code: "WE",
        name: "Washed Erythrocyte (Sel Darah Merah Cuci)",
        isbt_code: Some("E0510"),
        required_storage_type: StorageType::Chiller,
        min_temp_c: 2,
        max_temp_c: 6,
        default_shelf_life_days: 1,
        default_volume_ml: 200,
        min_stock_threshold: 2,
        is_returnable: false,
        description: "Sel darah merah yang telah dicuci dengan NaCl 0,9%; masa simpan singkat (24 jam).",
    },
    BloodComponentSpec {
        code: "LP",
        name: "Liquid Plasma (Plasma Cair)",
        isbt_code: Some("E4615"),
        required_storage_type: StorageType::Chiller,
        min_temp_c: 2,
        max_temp_c: 6,
        default_shelf_life_days: 26,
        default_volume_ml: 200,
        min_stock_threshold: 3,
        is_returnable: false,
        description: "Plasma cair non-beku yang disimpan pada suhu chiller.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BloodComponentSeedSummary {
    pub created: usize,
    pub updated: usize,
    pub total: usize,
}

pub async fn seed_blood_components() -> laravel::Result<BloodComponentSeedSummary> {
    db::transaction(async |_| {
        let mut created = 0;
        let mut updated = 0;

        for spec in DEFAULT_BLOOD_COMPONENTS {
            let min_temp_c = Decimal::from(spec.min_temp_c);
            let max_temp_c = Decimal::from(spec.max_temp_c);
            let isbt_code = spec.isbt_code.map(str::to_owned);
            let description = Some(spec.description.to_owned());

            if let Some(mut existing) = BloodComponent::query()
                .filter(BloodComponent::code.eq(spec.code))
                .first()
                .await?
            {
                update!(existing {
                    name: spec.name,
                    isbt_code,
                    required_storage_type: spec.required_storage_type,
                    min_temp_c,
                    max_temp_c,
                    default_shelf_life_days: spec.default_shelf_life_days,
                    default_volume_ml: Some(spec.default_volume_ml),
                    min_stock_threshold: spec.min_stock_threshold,
                    is_returnable: spec.is_returnable,
                    is_active: true,
                    description,
                })
                .await?;
                updated += 1;
            } else {
                create!(BloodComponent {
                    code: spec.code,
                    name: spec.name,
                    isbt_code,
                    required_storage_type: spec.required_storage_type,
                    min_temp_c,
                    max_temp_c,
                    default_shelf_life_days: spec.default_shelf_life_days,
                    default_volume_ml: Some(spec.default_volume_ml),
                    min_stock_threshold: spec.min_stock_threshold,
                    is_returnable: spec.is_returnable,
                    is_active: true,
                    description,
                })
                .await?;
                created += 1;
            }
        }

        Ok(BloodComponentSeedSummary {
            created,
            updated,
            total: DEFAULT_BLOOD_COMPONENTS.len(),
        })
    })
    .await
}
