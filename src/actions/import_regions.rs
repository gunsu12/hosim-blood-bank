use std::collections::HashMap;

use laravel::db;
use laravel::model::row;

use crate::models::{AdministrativeRegion, RegionLevel};

pub const DEFAULT_WILAYAH_URL: &str = "https://raw.githubusercontent.com/cahyadsn/wilayah/master/db/wilayah.sql";
pub const DEFAULT_KODEPOS_URL: &str =
    "https://raw.githubusercontent.com/cahyadsn/wilayah_kodepos/main/db/wilayah_kodepos.sql";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedRegion {
    pub code: String,
    pub kemendagri_code: String,
    pub parent_code: Option<String>,
    pub level: RegionLevel,
    pub name: String,
    pub postal_code: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub total: usize,
    pub provinces: usize,
    pub cities: usize,
    pub districts: usize,
    pub villages: usize,
    pub with_postal_code: usize,
}

pub fn parse_kodepos_sql(sql: &str) -> HashMap<String, String> {
    let mut postal_codes = HashMap::new();

    for (raw_code, raw_postal) in parse_sql_string_pairs(sql) {
        let code = AdministrativeRegion::normalize_code(&raw_code);
        let postal = raw_postal.trim();

        if code.len() == 10 && postal.len() == 5 && postal.bytes().all(|b| b.is_ascii_digit()) {
            postal_codes.insert(code, postal.to_owned());
        }
    }

    postal_codes
}

pub fn parse_wilayah_sql(sql: &str, postal_codes: &HashMap<String, String>) -> Vec<ParsedRegion> {
    let mut regions: Vec<ParsedRegion> = Vec::new();
    let mut index_by_code: HashMap<String, usize> = HashMap::new();

    for (raw_code, raw_name) in parse_sql_string_pairs(sql) {
        let kemendagri_code = raw_code.trim().to_owned();
        let code = AdministrativeRegion::normalize_code(&kemendagri_code);
        let name = raw_name.trim().to_owned();

        let Some((level, parent_code)) = AdministrativeRegion::infer_level_and_parent(&code) else {
            continue;
        };

        if name.is_empty() {
            continue;
        }

        let postal_code = (level == RegionLevel::Village)
            .then(|| postal_codes.get(&code).cloned())
            .flatten();

        let region = ParsedRegion {
            code: code.clone(),
            kemendagri_code,
            parent_code,
            level,
            name,
            postal_code,
        };

        if let Some(&existing_index) = index_by_code.get(&code) {
            regions[existing_index] = region;
        } else {
            index_by_code.insert(code, regions.len());
            regions.push(region);
        }
    }

    regions
}

pub async fn import_regions(regions: Vec<ParsedRegion>) -> laravel::Result<ImportSummary> {
    let mut summary = ImportSummary {
        total: regions.len(),
        ..Default::default()
    };

    for region in &regions {
        match region.level {
            RegionLevel::Province => summary.provinces += 1,
            RegionLevel::City => summary.cities += 1,
            RegionLevel::District => summary.districts += 1,
            RegionLevel::Village => summary.villages += 1,
        }
        if region.postal_code.is_some() {
            summary.with_postal_code += 1;
        }
    }

    if regions.is_empty() {
        return Ok(summary);
    }

    db::transaction(async |_| {
        for chunk in regions.chunks(1000) {
            let rows = chunk.iter().map(|region| {
                row!(AdministrativeRegion {
                    code: &region.code,
                    kemendagri_code: &region.kemendagri_code,
                    parent_code: region.parent_code.as_deref(),
                    level: region.level,
                    name: &region.name,
                    postal_code: region.postal_code.as_deref(),
                })
            });

            AdministrativeRegion::upsert(
                rows,
                [AdministrativeRegion::code],
                (
                    AdministrativeRegion::kemendagri_code,
                    AdministrativeRegion::parent_code,
                    AdministrativeRegion::level,
                    AdministrativeRegion::name,
                    AdministrativeRegion::postal_code,
                ),
            )
            .await?;
        }

        Ok::<(), laravel::Error>(())
    })
    .await?;

    Ok(summary)
}

fn parse_sql_string_pairs(sql: &str) -> Vec<(String, String)> {
    sql.lines().filter_map(parse_sql_pair_line).collect()
}

fn parse_sql_pair_line(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix('(')?.trim_start();
    let (first, rest) = parse_sql_string_literal(rest)?;
    let rest = rest.trim_start().strip_prefix(',')?.trim_start();
    let (second, _) = parse_sql_string_literal(rest)?;

    Some((first, second))
}

fn parse_sql_string_literal(input: &str) -> Option<(String, &str)> {
    let rest = input.strip_prefix('\'')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();

    while let Some((idx, ch)) = chars.next() {
        match ch {
            '\\' => {
                if let Some((_, escaped)) = chars.next() {
                    out.push(escaped);
                } else {
                    return None;
                }
            }
            '\'' => {
                if let Some((_, next_ch)) = chars.clone().next()
                    && next_ch == '\''
                {
                    chars.next();
                    out.push('\'');
                } else {
                    return Some((out, &rest[idx + 1..]));
                }
            }
            other => out.push(other),
        }
    }

    None
}
