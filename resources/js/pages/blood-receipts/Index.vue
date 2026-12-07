<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import {
    getReceiptStatusMeta,
    getSupplySchemeMeta,
    getTransportConditionMeta,
    RECEIPT_STATUS_OPTIONS,
    SUPPLY_SCHEME_OPTIONS,
} from '@/lib/bloodStock';
import type { BloodReceipt, BloodReceiptFilters, BloodReceiptStatus, Paginated, SupplyScheme } from '@/types';

interface SupplierOption {
    uuid: string;
    name: string;
}

const props = defineProps<{
    receipts: Paginated<BloodReceipt>;
    filters: BloodReceiptFilters;
    suppliers: SupplierOption[];
}>();

const { can } = useAuth();

const searchQuery = ref(props.filters.search ?? '');
const supplierFilter = ref(props.filters.supplier_uuid ?? '');
const schemeFilter = ref<SupplyScheme | ''>(props.filters.supply_scheme ?? '');
const statusFilter = ref<BloodReceiptStatus | ''>(props.filters.status ?? '');

const hasActiveFilter = computed(() =>
    Boolean(props.filters.search || props.filters.supplier_uuid || props.filters.supply_scheme || props.filters.status),
);

watch(
    () => props.filters,
    (value) => {
        searchQuery.value = value.search ?? '';
        supplierFilter.value = value.supplier_uuid ?? '';
        schemeFilter.value = value.supply_scheme ?? '';
        statusFilter.value = value.status ?? '';
    },
    { deep: true },
);

function submitFilters() {
    const query: Record<string, string> = {};
    if (searchQuery.value.trim()) query.search = searchQuery.value.trim();
    if (supplierFilter.value) query.supplier_uuid = supplierFilter.value;
    if (schemeFilter.value) query.supply_scheme = schemeFilter.value;
    if (statusFilter.value) query.status = statusFilter.value;

    router.get('/blood-receipts', query, { preserveState: true, replace: true });
}

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
}

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    const date = new Date(`${raw}T00:00:00`);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleDateString('id-ID', { dateStyle: 'medium' });
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}
</script>

<template>
    <Head title="Penerimaan Darah" />

    <AppLayout
        title="Penerimaan Darah (Dropping)"
        subtitle="Catat serah terima darah dari UTD PMI beserta suhu datang, status verifikasi, dan jatuh tempo retur"
    >
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/blood-receipts"
                            method="get"
                            class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:flex lg:flex-wrap lg:items-end"
                            @submit.prevent="submitFilters"
                        >
                            <div class="sm:col-span-2 lg:min-w-56 lg:flex-1">
                                <label for="receipt-search" class="sr-only">Cari penerimaan</label>
                                <input
                                    id="receipt-search"
                                    v-model="searchQuery"
                                    name="search"
                                    type="search"
                                    maxlength="100"
                                    placeholder="Cari nomor penerimaan, surat jalan, atau pengantar..."
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                            </div>
                            <div class="lg:w-48">
                                <select
                                    v-model="supplierFilter"
                                    aria-label="Filter asal darah"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option value="">Semua UTD</option>
                                    <option v-for="s in suppliers" :key="s.uuid" :value="s.uuid">{{ s.name }}</option>
                                </select>
                            </div>
                            <div class="lg:w-44">
                                <select
                                    v-model="schemeFilter"
                                    aria-label="Filter skema"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option value="">Semua Skema</option>
                                    <option v-for="opt in SUPPLY_SCHEME_OPTIONS" :key="opt.value" :value="opt.value">
                                        {{ opt.label }}
                                    </option>
                                </select>
                            </div>
                            <div class="lg:w-44">
                                <select
                                    v-model="statusFilter"
                                    aria-label="Filter status"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option value="">Semua Status</option>
                                    <option v-for="opt in RECEIPT_STATUS_OPTIONS" :key="opt.value" :value="opt.value">
                                        {{ opt.label }}
                                    </option>
                                </select>
                            </div>
                            <div class="flex items-center gap-2">
                                <AppButton type="submit" variant="secondary">Terapkan</AppButton>
                                <Link
                                    v-if="hasActiveFilter"
                                    href="/blood-receipts"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 hover:bg-zinc-100"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('blood_receipts.create')"
                        href="/blood-receipts/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700"
                    >
                        Catat Penerimaan Baru
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex items-center justify-between">
                    <h2 class="text-base font-semibold text-zinc-900">Daftar Penerimaan Darah</h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ receipts.from ?? 0 }}–{{ receipts.to ?? 0 }} dari {{ receipts.total }} data
                    </p>
                </div>

                <div
                    v-if="receipts.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center text-sm text-zinc-700"
                >
                    Belum ada catatan penerimaan darah yang sesuai.
                </div>

                <div v-else class="table-wrapper">
                    <table class="w-full min-w-[50rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th class="px-4 py-3">Nomor Penerimaan</th>
                                <th class="px-4 py-3">Asal Darah &amp; Skema</th>
                                <th class="px-4 py-3">Waktu Terima &amp; Suhu</th>
                                <th class="px-4 py-3">Jatuh Tempo Retur</th>
                                <th class="px-4 py-3">Kantong &amp; Status</th>
                                <th class="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-200">
                            <tr v-for="receipt in receipts.data" :key="receipt.id" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top font-semibold text-zinc-900">
                                    <Link
                                        :href="`/blood-receipts/${receipt.id}`"
                                        class="font-mono text-xs text-red-700 underline-offset-4 hover:underline"
                                    >
                                        {{ receipt.receipt_number }}
                                    </Link>
                                    <p
                                        v-if="receipt.delivery_note_number"
                                        class="mt-0.5 text-xs font-normal text-zinc-600"
                                    >
                                        SJ: {{ receipt.delivery_note_number }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p class="font-medium text-zinc-900">{{ receipt.supplier?.name ?? '—' }}</p>
                                    <p class="mt-0.5 text-xs text-zinc-600">
                                        {{ getSupplySchemeMeta(receipt.supply_scheme).label }}
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p class="text-xs text-zinc-900">{{ formatTimestamp(receipt.received_at) }}</p>
                                    <span
                                        class="mt-1 inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-medium"
                                        :class="getTransportConditionMeta(receipt.transport_condition).badgeClass"
                                    >
                                        {{ receipt.arrival_temp_c !== null ? `${receipt.arrival_temp_c}°C · ` : ''
                                        }}{{ getTransportConditionMeta(receipt.transport_condition).label }}
                                    </span>
                                </td>
                                <td class="px-4 py-3.5 align-top text-xs text-zinc-800">
                                    {{ formatDate(receipt.return_due_date) }}
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getReceiptStatusMeta(receipt.status).badgeClass"
                                    >
                                        {{ getReceiptStatusMeta(receipt.status).label }}
                                    </span>
                                    <p class="mt-1 text-xs text-zinc-600">
                                        {{ receipt.blood_units_count ?? 0 }} kantong tercatat
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-right">
                                    <Link
                                        :href="`/blood-receipts/${receipt.id}`"
                                        class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 hover:bg-zinc-100"
                                    >
                                        Detail
                                    </Link>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <nav
                    v-if="receipts.last_page > 1"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">
                        Halaman {{ receipts.current_page }} dari {{ receipts.last_page }}
                    </p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in receipts.links" :key="index">
                            <Link
                                v-if="link.url"
                                :href="link.url"
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg px-3 py-1.5 text-xs font-medium"
                                :class="
                                    link.active
                                        ? 'bg-red-600 text-white'
                                        : 'border border-zinc-300 bg-white text-zinc-800 hover:bg-zinc-100'
                                "
                            >
                                {{ formatPaginationLabel(link.label) }}
                            </Link>
                            <span
                                v-else
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-1.5 text-xs text-zinc-400"
                            >
                                {{ formatPaginationLabel(link.label) }}
                            </span>
                        </template>
                    </div>
                </nav>
            </section>
        </div>
    </AppLayout>
</template>
