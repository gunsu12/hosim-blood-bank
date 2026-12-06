<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import RoleForm from '@/components/RoleForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { Permission } from '@/types';

defineProps<{
    permissions: Permission[];
}>();
</script>

<template>
    <Head title="Tambah Role" />

    <AppLayout title="Tambah Role" subtitle="Buat role baru dan pilih hak akses per modul">
        <div class="mx-auto max-w-5xl space-y-6">
            <div>
                <Link
                    href="/roles"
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
                    Kembali ke Daftar Role
                </Link>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="role-form-heading" class="text-lg font-semibold text-zinc-900">Formulir Data Role</h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Bidang bertanda <span class="font-semibold text-red-600">*</span> wajib diisi.
                    </p>
                </div>

                <RoleForm
                    :permissions="permissions"
                    action="/roles"
                    method="post"
                    submit-label="Simpan Role"
                    cancel-href="/roles"
                />
            </section>
        </div>
    </AppLayout>
</template>
