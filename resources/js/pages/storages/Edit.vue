<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import StorageForm from '@/components/StorageForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { LocationOption, Storage } from '@/types';

defineProps<{
    storage: Storage;
    locations: LocationOption[];
}>();
</script>

<template>
    <Head :title="`Ubah ${storage.name}`" />

    <AppLayout title="Ubah Unit Penyimpanan" :subtitle="storage.name">
        <div class="mx-auto max-w-4xl space-y-6">
            <div>
                <Link
                    :href="`/storages/${storage.id}`"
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
                    Kembali ke Detail Penyimpanan
                </Link>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="storage-form-heading" class="text-lg font-semibold text-zinc-900">
                        Perbarui Unit Penyimpanan
                    </h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        UUID: <span class="break-all font-mono text-xs text-zinc-800">{{ storage.id }}</span>
                    </p>
                </div>

                <StorageForm
                    :storage="storage"
                    :locations="locations"
                    :action="`/storages/${storage.id}`"
                    method="put"
                    submit-label="Simpan Perubahan"
                    :cancel-href="`/storages/${storage.id}`"
                />
            </section>
        </div>
    </AppLayout>
</template>
