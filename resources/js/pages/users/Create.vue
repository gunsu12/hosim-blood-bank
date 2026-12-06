<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import UserForm from '@/components/UserForm.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { Role } from '@/types';

defineProps<{
    roles: Role[];
}>();

const { can } = useAuth();
</script>

<template>
    <Head title="Tambah Pengguna" />

    <AppLayout title="Tambah Pengguna" subtitle="Buat akun pengguna baru dan tetapkan role aksesnya">
        <div class="mx-auto max-w-4xl space-y-6">
            <div>
                <Link
                    href="/users"
                    class="inline-flex items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-4"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M12.5 15 7.5 10l5-5" />
                    </svg>
                    Kembali ke Daftar Pengguna
                </Link>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="user-form-heading" class="text-lg font-semibold text-zinc-900">Formulir Data Pengguna</h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Bidang bertanda <span class="font-semibold text-red-600">*</span> wajib diisi.
                    </p>
                </div>

                <UserForm
                    :roles="roles"
                    action="/users"
                    method="post"
                    submit-label="Simpan Pengguna"
                    cancel-href="/users"
                    :can-update-profile="true"
                    :can-assign-roles="can('users.assign_roles')"
                />
            </section>
        </div>
    </AppLayout>
</template>
