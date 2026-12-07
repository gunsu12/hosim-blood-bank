<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodReceiptForm from '@/components/BloodReceiptForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { ReceiptVerificationMode } from '@/types';

interface SupplierOption {
    uuid: string;
    name: string;
    facility_code: string | null;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
}

defineProps<{
    suppliers: SupplierOption[];
    receipt_verification_mode: ReceiptVerificationMode;
}>();
</script>

<template>
    <Head title="Catat Penerimaan Darah" />

    <AppLayout
        title="Catat Penerimaan Darah"
        subtitle="Buat dokumen serah terima darah dari UTD PMI sebelum mendaftarkan kantong darah"
    >
        <div class="mx-auto max-w-4xl space-y-6">
            <Link href="/blood-receipts" class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900">
                &larr; Kembali ke Daftar Penerimaan
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 class="text-lg font-semibold text-zinc-900">Formulir Penerimaan Darah</h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        Catat informasi surat jalan, suhu kedatangan, dan jadwal jatuh tempo retur sesuai PKS.
                    </p>
                </div>

                <BloodReceiptForm
                    :suppliers="suppliers"
                    :receipt-verification-mode="receipt_verification_mode"
                    action="/blood-receipts"
                    method="post"
                    submit-label="Simpan Penerimaan"
                    cancel-href="/blood-receipts"
                />
            </section>
        </div>
    </AppLayout>
</template>
