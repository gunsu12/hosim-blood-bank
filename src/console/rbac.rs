use laravel::console::{Console, command};

use crate::actions::seed_rbac::{assign_role_by_email, seed_rbac};

/// Seed role dan permission bawaan sistem RBAC (idempoten).
#[command("rbac:seed")]
pub async fn seed(
    /// Email pengguna yang otomatis diberi role Super Admin (opsional).
    #[arg(long)]
    super_admin: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    console.info("Menyinkronkan permission dan role bawaan RBAC...");

    let summary = seed_rbac().await?;
    console.success(format!(
        "RBAC berhasil disinkronkan: {} permission dan {} role bawaan.",
        summary.permissions, summary.roles,
    ));

    if let Some(email) = super_admin {
        let (user, role) = assign_role_by_email(&email, "super_admin").await?;
        console.success(format!(
            "Role \"{}\" ({}) berhasil diberikan ke {} ({}).",
            role.name, role.slug, user.name, user.email,
        ));
    }

    Ok(())
}

/// Berikan role RBAC tertentu ke pengguna berdasarkan alamat email.
#[command("rbac:assign-role")]
pub async fn assign_role(email: String, role: String, console: &mut Console) -> laravel::Result<()> {
    let (user, assigned_role) = assign_role_by_email(&email, &role).await?;

    console.success(format!(
        "Role \"{}\" ({}) berhasil diberikan ke {} ({}).",
        assigned_role.name, assigned_role.slug, user.name, user.email,
    ));

    Ok(())
}
