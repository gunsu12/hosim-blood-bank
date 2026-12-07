<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import BloodUnitForm from '@/components/BloodUnitForm.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { BloodReceiptStatus, BloodUnit, StorageStatus, StorageType, SupplyScheme } from '@/types';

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
    unit: BloodUnit;
    components: ComponentOption[];
    storages: StorageOption[];
    suppliers: SupplierOption[];
    receipts: ReceiptOption[];
}>();
</script>

<template>
    <Head :title="`Ubah ${unit.bag_number}`" />

    <AppLayout :title="`Ubah ${unit.bag_number} (${unit.division_code})`" subtitle="Perbarui data kantong darah">
        <div class="mx-auto max-w-5xl space-y-6">
            <Link
                :href="`/blood-units/${unit.id}`"
                class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900"
            >
                &larr; Kembali ke Detail Kantong
            </Link>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <BloodUnitForm
                    :unit="unit"
                    :components="components"
                    :storages="storages"
                    :suppliers="suppliers"
                    :receipts="receipts"
                    :action="`/blood-units/${unit.id}`"
                    method="put"
                    submit-label="Simpan Perubahan"
                    :cancel-href="`/blood-units/${unit.id}`"
                />
            </section>
        </div>
    </AppLayout>
</template>
