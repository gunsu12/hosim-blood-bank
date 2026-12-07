<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodComponentForm from '@/components/BloodComponentForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { BloodComponent } from '@/types';

defineProps<{
    component: BloodComponent;
}>();
</script>

<template>
    <Head :title="`Ubah ${component.code}`" />

    <AppLayout :title="`Ubah ${component.name}`" subtitle="Perbarui spesifikasi komponen darah">
        <div class="mx-auto max-w-4xl space-y-6">
            <Link
                :href="`/blood-components/${component.id}`"
                class="inline-flex w-fit items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900"
            >
                &larr; Kembali ke Detail Komponen
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="blood-component-form-heading" class="text-lg font-semibold text-zinc-900">
                        Perbarui Spesifikasi Komponen
                    </h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Sesuaikan rentang suhu, masa simpan default, atau status aktif komponen ini.
                    </p>
                </div>

                <BloodComponentForm
                    :component="component"
                    :action="`/blood-components/${component.id}`"
                    method="put"
                    submit-label="Simpan Perubahan"
                    :cancel-href="`/blood-components/${component.id}`"
                />
            </section>
        </div>
    </AppLayout>
</template>
