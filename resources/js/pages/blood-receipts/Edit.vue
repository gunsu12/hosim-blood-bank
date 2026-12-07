<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodReceiptForm from '@/components/BloodReceiptForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { BloodReceipt } from '@/types';

interface SupplierOption {
    uuid: string;
    name: string;
    facility_code: string | null;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
}

defineProps<{
    receipt: BloodReceipt;
    suppliers: SupplierOption[];
}>();
</script>

<template>
    <Head :title="`Ubah ${receipt.receipt_number}`" />

    <AppLayout :title="`Ubah ${receipt.receipt_number}`" subtitle="Perbarui informasi dokumen penerimaan darah">
        <div class="mx-auto max-w-4xl space-y-6">
            <Link
                :href="`/blood-receipts/${receipt.id}`"
                class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900"
            >
                &larr; Kembali ke Detail Penerimaan
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <BloodReceiptForm
                    :receipt="receipt"
                    :suppliers="suppliers"
                    :action="`/blood-receipts/${receipt.id}`"
                    method="put"
                    submit-label="Simpan Perubahan"
                    :cancel-href="`/blood-receipts/${receipt.id}`"
                />
            </section>
        </div>
    </AppLayout>
</template>
