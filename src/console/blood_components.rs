use laravel::console::{Console, command};

use crate::actions::seed_blood_components::seed_blood_components;

/// Seed master komponen darah standar PMI / BDRS sesuai Permenkes 91/2015 (idempoten).
#[command("blood-components:seed")]
pub async fn seed(console: &mut Console) -> laravel::Result<()> {
    console.info("Menyinkronkan master komponen darah standar PMI / BDRS...");

    let summary = seed_blood_components().await?;
    console.success(format!(
        "Master komponen darah tersinkron: {} total ({} baru, {} diperbarui).",
        summary.total, summary.created, summary.updated,
    ));

    Ok(())
}
