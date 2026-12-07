<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodUnitForm from '@/components/BloodUnitForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { BloodReceiptStatus, ReceiptVerificationMode, StorageStatus, StorageType, SupplyScheme } from '@/types';

interface ComponentOption {
    id: string;
    code: string;
    name: string;
    required_storage_type: StorageType;
    default_shelf_life_days: number;
    default_volume_ml: number | null;
    is_returnable: boolean;
}

interface StorageOption {
    id: string;
    code: string | null;
    name: string;
    type: StorageType;
    status: StorageStatus;
    capacity: number | null;
}

interface SupplierOption {
    uuid: string;
    name: string;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
}

interface ReceiptOption {
    id: string;
    receipt_number: string;
    supplier_uuid: string;
    supply_scheme: SupplyScheme;
    retention_days: number | null;
    return_due_date: string | null;
    received_at: string;
    status: BloodReceiptStatus;
}

defineProps<{
    components: ComponentOption[];
    storages: StorageOption[];
    suppliers: SupplierOption[];
    receipts: ReceiptOption[];
    default_blood_receipt_id: string | null;
    receipt_verification_mode: ReceiptVerificationMode;
}>();
</script>

<template>
    <Head title="Tambah Kantong Darah" />

    <AppLayout
        title="Tambah Kantong Darah"
        subtitle="Daftarkan kantong darah individual lengkap dengan golongan, komponen, lokasi simpan, dan jadwal retur"
    >
        <div class="mx-auto max-w-5xl space-y-6">
            <Link href="/blood-units" class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900">
                &larr; Kembali ke Daftar Stok Darah
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <BloodUnitForm
                    :components="components"
                    :storages="storages"
                    :suppliers="suppliers"
                    :receipts="receipts"
                    :default-blood-receipt-id="default_blood_receipt_id"
                    :receipt-verification-mode="receipt_verification_mode"
                    action="/blood-units"
                    method="post"
                    submit-label="Simpan Kantong Darah"
                    cancel-href="/blood-units"
                />
            </section>
        </div>
    </AppLayout>
</template>
