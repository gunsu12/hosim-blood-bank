<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import SupplierForm from '@/components/SupplierForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { AdministrativeRegionOption } from '@/types';

defineProps<{
    provinces: AdministrativeRegionOption[];
}>();
</script>

<template>
    <Head title="Tambah Asal Darah" />

    <AppLayout title="Tambah Asal Darah" subtitle="Tambahkan data instansi atau unit penyedia darah baru">
        <div class="mx-auto max-w-4xl space-y-6">
            <div>
                <Link
                    href="/suppliers"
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
                    Kembali ke Daftar Asal Darah
                </Link>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="supplier-form-heading" class="text-lg font-semibold text-zinc-900">
                        Formulir Data Asal Darah
                    </h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Bidang bertanda <span class="font-semibold text-red-600">*</span> wajib diisi.
                    </p>
                </div>

                <SupplierForm
                    :provinces="provinces"
                    action="/suppliers"
                    method="post"
                    submit-label="Simpan Data"
                    cancel-href="/suppliers"
                />
            </section>
        </div>
    </AppLayout>
</template>
