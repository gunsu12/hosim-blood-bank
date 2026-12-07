use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::models::{Permission, Role, User};

struct PermissionSpec {
    slug: &'static str,
    name: &'static str,
    module: &'static str,
    description: &'static str,
}

struct RoleSpec {
    slug: &'static str,
    name: &'static str,
    description: &'static str,
    is_system: bool,
    permission_slugs: &'static [&'static str],
}

const PERMISSIONS: &[PermissionSpec] = &[
    PermissionSpec {
        slug: "suppliers.view",
        name: "Lihat Asal Darah",
        module: "suppliers",
        description: "Melihat daftar dan detail instansi penyedia darah.",
    },
    PermissionSpec {
        slug: "suppliers.create",
        name: "Tambah Asal Darah",
        module: "suppliers",
        description: "Menambahkan data instansi penyedia darah baru.",
    },
    PermissionSpec {
        slug: "suppliers.update",
        name: "Ubah Asal Darah",
        module: "suppliers",
        description: "Memperbarui data instansi penyedia darah.",
    },
    PermissionSpec {
        slug: "suppliers.delete",
        name: "Hapus Asal Darah",
        module: "suppliers",
        description: "Menghapus data instansi penyedia darah.",
    },
    PermissionSpec {
        slug: "locations.view",
        name: "Lihat Lokasi",
        module: "locations",
        description: "Melihat daftar dan detail lokasi ruangan penyimpanan.",
    },
    PermissionSpec {
        slug: "locations.create",
        name: "Tambah Lokasi",
        module: "locations",
        description: "Menambahkan lokasi penyimpanan baru.",
    },
    PermissionSpec {
        slug: "locations.update",
        name: "Ubah Lokasi",
        module: "locations",
        description: "Memperbarui data lokasi penyimpanan.",
    },
    PermissionSpec {
        slug: "locations.delete",
        name: "Hapus Lokasi",
        module: "locations",
        description: "Menghapus lokasi yang tidak memiliki unit penyimpanan.",
    },
    PermissionSpec {
        slug: "storages.view",
        name: "Lihat Penyimpanan",
        module: "storages",
        description: "Melihat daftar dan detail chiller, cool box, freezer, dan unit lainnya.",
    },
    PermissionSpec {
        slug: "storages.create",
        name: "Tambah Penyimpanan",
        module: "storages",
        description: "Menambahkan unit penyimpanan darah baru.",
    },
    PermissionSpec {
        slug: "storages.update",
        name: "Ubah Penyimpanan",
        module: "storages",
        description: "Memperbarui data atau lokasi unit penyimpanan.",
    },
    PermissionSpec {
        slug: "storages.delete",
        name: "Hapus Penyimpanan",
        module: "storages",
        description: "Menghapus unit penyimpanan darah.",
    },
    PermissionSpec {
        slug: "blood_components.view",
        name: "Lihat Komponen Darah",
        module: "blood_components",
        description: "Melihat daftar dan detail master komponen darah.",
    },
    PermissionSpec {
        slug: "blood_components.create",
        name: "Tambah Komponen Darah",
        module: "blood_components",
        description: "Menambahkan jenis komponen darah baru beserta aturan suhu dan masa simpannya.",
    },
    PermissionSpec {
        slug: "blood_components.update",
        name: "Ubah Komponen Darah",
        module: "blood_components",
        description: "Memperbarui spesifikasi komponen darah.",
    },
    PermissionSpec {
        slug: "blood_components.delete",
        name: "Hapus Komponen Darah",
        module: "blood_components",
        description: "Menghapus master komponen darah.",
    },
    PermissionSpec {
        slug: "blood_receipts.view",
        name: "Lihat Penerimaan Darah",
        module: "blood_receipts",
        description: "Melihat daftar dan detail penerimaan dropping darah dari UTD.",
    },
    PermissionSpec {
        slug: "blood_receipts.create",
        name: "Catat Penerimaan Darah",
        module: "blood_receipts",
        description: "Mencatat dokumen penerimaan atau dropping darah baru dari UTD.",
    },
    PermissionSpec {
        slug: "blood_receipts.update",
        name: "Ubah Penerimaan Darah",
        module: "blood_receipts",
        description: "Memperbarui atau menghapus draft dokumen penerimaan darah.",
    },
    PermissionSpec {
        slug: "blood_receipts.verify",
        name: "Verifikasi Penerimaan Darah",
        module: "blood_receipts",
        description: "Memverifikasi penerimaan darah dan merilis kantong lolos mutu menjadi Available.",
    },
    PermissionSpec {
        slug: "blood_units.view",
        name: "Lihat Stok Darah",
        module: "blood_units",
        description: "Melihat inventaris kantong darah individual dan riwayat mutasinya.",
    },
    PermissionSpec {
        slug: "blood_units.create",
        name: "Tambah Stok Kantong Darah",
        module: "blood_units",
        description: "Mendaftarkan kantong darah baru ke inventaris BDRS.",
    },
    PermissionSpec {
        slug: "blood_units.update",
        name: "Ubah Data Kantong Darah",
        module: "blood_units",
        description: "Memperbarui detail kantong darah atau melepaskan status karantina.",
    },
    PermissionSpec {
        slug: "blood_units.move",
        name: "Pindahkan Penyimpanan Kantong",
        module: "blood_units",
        description: "Memindahkan kantong darah antar unit chiller, freezer, atau agitator.",
    },
    PermissionSpec {
        slug: "blood_units.quarantine",
        name: "Karantina Kantong Darah",
        module: "blood_units",
        description: "Menempatkan kantong darah dalam status karantina.",
    },
    PermissionSpec {
        slug: "blood_units.discard",
        name: "Musnahkan Kantong Darah",
        module: "blood_units",
        description: "Menandai kantong darah sebagai dimusnahkan (discarded) atau menghapus draft.",
    },
    PermissionSpec {
        slug: "settings.view",
        name: "Lihat Pengaturan Sistem",
        module: "settings",
        description: "Melihat konfigurasi SOP BDRS dan ambang peringatan sistem.",
    },
    PermissionSpec {
        slug: "settings.update",
        name: "Ubah Pengaturan Sistem",
        module: "settings",
        description: "Mengubah alur verifikasi penerimaan darah, ambang peringatan, dan aturan cold chain.",
    },
    PermissionSpec {
        slug: "roles.view",
        name: "Lihat Role & Hak Akses",
        module: "roles",
        description: "Melihat daftar role dan matriks izin sistem.",
    },
    PermissionSpec {
        slug: "roles.create",
        name: "Tambah Role",
        module: "roles",
        description: "Membuat role baru dan memilih izinnya.",
    },
    PermissionSpec {
        slug: "roles.update",
        name: "Ubah Role",
        module: "roles",
        description: "Mengubah nama, deskripsi, dan daftar izin role.",
    },
    PermissionSpec {
        slug: "roles.delete",
        name: "Hapus Role",
        module: "roles",
        description: "Menghapus role kustom yang tidak sedang digunakan.",
    },
    PermissionSpec {
        slug: "users.view",
        name: "Lihat Pengguna",
        module: "users",
        description: "Melihat daftar pengguna terdaftar beserta role mereka.",
    },
    PermissionSpec {
        slug: "users.create",
        name: "Tambah Pengguna",
        module: "users",
        description: "Menambahkan akun pengguna baru beserta password awal.",
    },
    PermissionSpec {
        slug: "users.update",
        name: "Ubah Pengguna",
        module: "users",
        description: "Memperbarui profil nama, email, dan password pengguna.",
    },
    PermissionSpec {
        slug: "users.delete",
        name: "Hapus Pengguna",
        module: "users",
        description: "Menghapus akun pengguna non-sistem.",
    },
    PermissionSpec {
        slug: "users.assign_roles",
        name: "Atur Role Pengguna",
        module: "users",
        description: "Menetapkan atau mencabut role pada pengguna.",
    },
];

const ROLES: &[RoleSpec] = &[
    RoleSpec {
        slug: Role::SUPER_ADMIN,
        name: "Super Admin",
        description: "Akses penuh ke seluruh modul sistem, role sistem, dan manajemen pengguna.",
        is_system: true,
        permission_slugs: &[
            "suppliers.view",
            "suppliers.create",
            "suppliers.update",
            "suppliers.delete",
            "locations.view",
            "locations.create",
            "locations.update",
            "locations.delete",
            "storages.view",
            "storages.create",
            "storages.update",
            "storages.delete",
            "blood_components.view",
            "blood_components.create",
            "blood_components.update",
            "blood_components.delete",
            "blood_receipts.view",
            "blood_receipts.create",
            "blood_receipts.update",
            "blood_receipts.verify",
            "blood_units.view",
            "blood_units.create",
            "blood_units.update",
            "blood_units.move",
            "blood_units.quarantine",
            "blood_units.discard",
            "settings.view",
            "settings.update",
            "roles.view",
            "roles.create",
            "roles.update",
            "roles.delete",
            "users.view",
            "users.create",
            "users.update",
            "users.delete",
            "users.assign_roles",
        ],
    },
    RoleSpec {
        slug: "admin",
        name: "Admin BDRS",
        description: "Mengelola operasional asal darah, lokasi, penyimpanan, serta penetapan role non-sistem.",
        is_system: false,
        permission_slugs: &[
            "suppliers.view",
            "suppliers.create",
            "suppliers.update",
            "suppliers.delete",
            "locations.view",
            "locations.create",
            "locations.update",
            "locations.delete",
            "storages.view",
            "storages.create",
            "storages.update",
            "storages.delete",
            "blood_components.view",
            "blood_components.create",
            "blood_components.update",
            "blood_components.delete",
            "blood_receipts.view",
            "blood_receipts.create",
            "blood_receipts.update",
            "blood_receipts.verify",
            "blood_units.view",
            "blood_units.create",
            "blood_units.update",
            "blood_units.move",
            "blood_units.quarantine",
            "blood_units.discard",
            "settings.view",
            "settings.update",
            "roles.view",
            "users.view",
            "users.create",
            "users.update",
            "users.delete",
            "users.assign_roles",
        ],
    },
    RoleSpec {
        slug: "operator",
        name: "Petugas BDRS",
        description: "Melihat, menambah, dan memperbarui data operasional asal darah, lokasi, dan penyimpanan.",
        is_system: false,
        permission_slugs: &[
            "suppliers.view",
            "suppliers.create",
            "suppliers.update",
            "locations.view",
            "locations.create",
            "locations.update",
            "storages.view",
            "storages.create",
            "storages.update",
            "blood_components.view",
            "blood_receipts.view",
            "blood_receipts.create",
            "blood_receipts.update",
            "blood_receipts.verify",
            "blood_units.view",
            "blood_units.create",
            "blood_units.update",
            "blood_units.move",
            "blood_units.quarantine",
            "settings.view",
        ],
    },
    RoleSpec {
        slug: "viewer",
        name: "Viewer",
        description: "Akses baca saja untuk melihat data asal darah, lokasi, dan penyimpanan.",
        is_system: false,
        permission_slugs: &[
            "suppliers.view",
            "locations.view",
            "storages.view",
            "blood_components.view",
            "blood_receipts.view",
            "blood_units.view",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RbacSeedSummary {
    pub permissions: usize,
    pub roles: usize,
}

pub async fn seed_rbac() -> laravel::Result<RbacSeedSummary> {
    db::transaction(async |_| {
        let mut permission_ids: HashMap<&'static str, Uuid> = HashMap::with_capacity(PERMISSIONS.len());

        for spec in PERMISSIONS {
            let permission = if let Some(mut existing) = Permission::query()
                .filter(Permission::slug.eq(spec.slug))
                .first()
                .await?
            {
                update!(existing {
                    name: spec.name,
                    module: spec.module,
                    description: Some(spec.description.to_owned()),
                })
                .await?;
                existing
            } else {
                create!(Permission {
                    name: spec.name,
                    slug: spec.slug,
                    module: spec.module,
                    description: Some(spec.description.to_owned()),
                })
                .await?
            };

            permission_ids.insert(spec.slug, permission.id);
        }

        for spec in ROLES {
            let role = if let Some(mut existing) = Role::query().filter(Role::slug.eq(spec.slug)).first().await? {
                update!(existing {
                    name: spec.name,
                    description: Some(spec.description.to_owned()),
                    is_system: spec.is_system,
                })
                .await?;
                existing
            } else {
                create!(Role {
                    name: spec.name,
                    slug: spec.slug,
                    description: Some(spec.description.to_owned()),
                    is_system: spec.is_system,
                })
                .await?
            };

            let ids: Vec<Uuid> = spec
                .permission_slugs
                .iter()
                .filter_map(|slug| permission_ids.get(slug).copied())
                .collect();

            role.permissions().sync(&ids).await?;
        }

        Ok(RbacSeedSummary {
            permissions: PERMISSIONS.len(),
            roles: ROLES.len(),
        })
    })
    .await
}

pub async fn assign_role_to_user(user: &User, role_slug: &str) -> laravel::Result<Role> {
    db::transaction(async |_| {
        let role = Role::query().filter(Role::slug.eq(role_slug)).first_or_fail().await?;

        let already_assigned = Role::query()
            .filter(Role::id.eq(role.id))
            .has_where(Role::users, User::id.eq(user.id))
            .exists()
            .await?;

        if !already_assigned {
            user.roles().attach(&role).await?;
        }

        Ok(role)
    })
    .await
}

pub async fn assign_role_by_email(email: &str, role_slug: &str) -> laravel::Result<(User, Role)> {
    let normalized_email = email.trim().to_ascii_lowercase();
    let user = User::query()
        .filter(User::email.eq(&normalized_email))
        .first_or_fail()
        .await?;
    let role = assign_role_to_user(&user, role_slug).await?;

    Ok((user, role))
}
