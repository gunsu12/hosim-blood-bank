use std::collections::HashMap;
use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::http::client;
use laravel::time::ToSpan;

use crate::actions::import_regions::{
    DEFAULT_KODEPOS_URL, DEFAULT_WILAYAH_URL, import_regions, parse_kodepos_sql, parse_wilayah_sql,
};

/// Import atau perbarui master kode wilayah administratif Indonesia (Kemendagri / SATUSEHAT).
#[command("regions:import")]
pub async fn import(
    /// File SQL wilayah lokal (opsional; default mengunduh dataset Kemendagri terbaru).
    #[arg(long)]
    file: Option<PathBuf>,
    /// File SQL kodepos lokal (opsional; default mengunduh dataset kodepos terbaru).
    #[arg(long)]
    kodepos_file: Option<PathBuf>,
    /// Lewati pengisian kode pos dari dataset wilayah_kodepos.
    #[arg(long)]
    without_postal_codes: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let wilayah_sql = match file {
        Some(path) => {
            console.info(format!("Membaca dataset wilayah dari {}...", path.display()));
            tokio::fs::read_to_string(&path).await?
        }
        None => {
            console.info(format!("Mengunduh dataset wilayah dari {DEFAULT_WILAYAH_URL}..."));
            client::get(DEFAULT_WILAYAH_URL)
                .timeout(60.seconds())
                .ensure_successful()
                .await?
                .text()
                .into_owned()
        }
    };

    let postal_codes = if without_postal_codes {
        HashMap::new()
    } else if let Some(path) = kodepos_file {
        console.info(format!("Membaca dataset kodepos dari {}...", path.display()));
        let sql = tokio::fs::read_to_string(&path).await?;
        parse_kodepos_sql(&sql)
    } else {
        console.info(format!("Mengunduh dataset kodepos dari {DEFAULT_KODEPOS_URL}..."));
        match client::get(DEFAULT_KODEPOS_URL)
            .timeout(60.seconds())
            .ensure_successful()
            .await
        {
            Ok(response) => parse_kodepos_sql(&response.text()),
            Err(error) => {
                console.warn(format!(
                    "Gagal mengunduh dataset kodepos ({error}). Melanjutkan impor tanpa kode pos."
                ));
                HashMap::new()
            }
        }
    };

    console.info("Memproses dan menyimpan data wilayah ke database...");
    let regions = parse_wilayah_sql(&wilayah_sql, &postal_codes);
    if regions.is_empty() {
        return Err(laravel::Error::msg(
            "Dataset wilayah tidak menghasilkan baris yang valid.",
        ));
    }

    let summary = import_regions(regions).await?;

    console.success(format!(
        "Impor wilayah selesai: {} total ({} provinsi, {} kab/kota, {} kecamatan, {} kelurahan/desa, {} dengan kode pos).",
        summary.total,
        summary.provinces,
        summary.cities,
        summary.districts,
        summary.villages,
        summary.with_postal_code,
    ));

    Ok(())
}
