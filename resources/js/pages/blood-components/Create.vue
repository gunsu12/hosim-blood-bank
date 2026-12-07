<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodComponentForm from '@/components/BloodComponentForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
</script>

<template>
    <Head title="Tambah Komponen Darah" />

    <AppLayout
        title="Tambah Komponen Darah"
        subtitle="Tambahkan jenis komponen darah beserta aturan suhu, masa simpan, dan kebijakan retur"
    >
        <div class="mx-auto max-w-4xl space-y-6">
            <Link
                href="/blood-components"
                class="inline-flex w-fit items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900"
            >
                &larr; Kembali ke Daftar Komponen Darah
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="blood-component-form-heading" class="text-lg font-semibold text-zinc-900">
                        Formulir Komponen Darah Baru
                    </h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Tentukan kode komponen, tipe unit penyimpanan yang kompatibel, serta rentang suhu aman.
                    </p>
                </div>

                <BloodComponentForm
                    action="/blood-components"
                    method="post"
                    submit-label="Simpan Komponen"
                    cancel-href="/blood-components"
                />
            </section>
        </div>
    </AppLayout>
</template>
