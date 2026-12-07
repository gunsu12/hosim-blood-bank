<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import {
    ABO_OPTIONS,
    BLOOD_UNIT_STATUS_OPTIONS,
    formatBloodGroup,
    getBloodUnitStatusMeta,
    RHESUS_OPTIONS,
} from '@/lib/bloodStock';
import type { AboGroup, BloodUnit, BloodUnitFilters, BloodUnitStatus, Paginated, Rhesus } from '@/types';

interface ComponentOption {
    id: string;
    code: string;
    name: string;
}

interface StorageOption {
    id: string;
    name: string;
}

const props = defineProps<{
    units: Paginated<BloodUnit>;
    filters: BloodUnitFilters;
    components: ComponentOption[];
    storages: StorageOption[];
    warning_days: number;
    expiry_warning_days: number;
}>();

const { can } = useAuth();

const searchQuery = ref(props.filters.search ?? '');
const componentFilter = ref(props.filters.blood_component_id ?? '');
const aboFilter = ref<AboGroup | ''>(props.filters.abo_group ?? '');
const rhesusFilter = ref<Rhesus | ''>(props.filters.rhesus ?? '');
const statusFilter = ref<BloodUnitStatus | ''>(props.filters.status ?? '');
const storageFilter = ref(props.filters.storage_id ?? '');
const alertFilter = ref(props.filters.alert ?? '');

const hasActiveFilter = computed(() =>
    Boolean(
        props.filters.search ||
        props.filters.blood_component_id ||
        props.filters.abo_group ||
        props.filters.rhesus ||
        props.filters.status ||
        props.filters.storage_id ||
        props.filters.alert,
    ),
);

watch(
    () => props.filters,
    (value) => {
        searchQuery.value = value.search ?? '';
        componentFilter.value = value.blood_component_id ?? '';
        aboFilter.value = value.abo_group ?? '';
        rhesusFilter.value = value.rhesus ?? '';
        statusFilter.value = value.status ?? '';
        storageFilter.value = value.storage_id ?? '';
        alertFilter.value = value.alert ?? '';
    },
    { deep: true },
);

function submitFilters() {
    const query: Record<string, string> = {};
    if (searchQuery.value.trim()) query.search = searchQuery.value.trim();
    if (componentFilter.value) query.blood_component_id = componentFilter.value;
    if (aboFilter.value) query.abo_group = aboFilter.value;
    if (rhesusFilter.value) query.rhesus = rhesusFilter.value;
    if (statusFilter.value) query.status = statusFilter.value;
    if (storageFilter.value) query.storage_id = storageFilter.value;
    if (alertFilter.value) query.alert = alertFilter.value;

    router.get('/blood-units', query, { preserveState: true, replace: true });
}

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    const date = new Date(`${raw}T00:00:00`);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleDateString('id-ID', { dateStyle: 'medium' });
}

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}
</script>

<template>
    <Head title="Stok Kantong Darah" />

    <AppLayout
        title="Stok Darah (Per Kantong)"
        subtitle="Pantau ketersediaan kantong darah, prioritas FEFO, dan jadwal jatuh tempo retur ke UTD PMI"
    >
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/blood-units"
                            method="get"
                            class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4"
                            @submit.prevent="submitFilters"
                        >
                            <input
                                v-model="searchQuery"
                                type="search"
                                placeholder="No. kantong, selang, rak..."
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm text-zinc-900"
                            />
                            <select
                                v-model="componentFilter"
                                aria-label="Filter komponen"
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                            >
                                <option value="">Semua Komponen</option>
                                <option v-for="c in components" :key="c.id" :value="c.id">
                                    {{ c.code }} — {{ c.name }}
                                </option>
                            </select>
                            <div class="flex gap-2">
                                <select
                                    v-model="aboFilter"
                                    aria-label="Filter ABO"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option value="">ABO</option>
                                    <option v-for="opt in ABO_OPTIONS" :key="opt.value" :value="opt.value">
                                        {{ opt.label }}
                                    </option>
                                </select>
                                <select
                                    v-model="rhesusFilter"
                                    aria-label="Filter Rhesus"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option value="">Rhesus</option>
                                    <option v-for="opt in RHESUS_OPTIONS" :key="opt.value" :value="opt.value">
                                        {{ opt.label }}
                                    </option>
                                </select>
                            </div>
                            <select
                                v-model="statusFilter"
                                aria-label="Filter status"
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                            >
                                <option value="">Semua Status</option>
                                <option v-for="opt in BLOOD_UNIT_STATUS_OPTIONS" :key="opt.value" :value="opt.value">
                                    {{ opt.label }}
                                </option>
                            </select>
                            <select
                                v-model="storageFilter"
                                aria-label="Filter penyimpanan"
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                            >
                                <option value="">Semua Penyimpanan</option>
                                <option v-for="s in storages" :key="s.id" :value="s.id">{{ s.name }}</option>
                            </select>
                            <select
                                v-model="alertFilter"
                                aria-label="Filter peringatan"
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                            >
                                <option value="">Semua Peringatan</option>
                                <option value="return_due">Jatuh Tempo Retur PMI (H-{{ warning_days }})</option>
                                <option value="near_expiry">Mendekati Kedaluwarsa (H-{{ expiry_warning_days }})</option>
                                <option value="expired">Sudah Kedaluwarsa</option>
                            </select>
                            <div class="flex items-center gap-2 sm:col-span-2">
                                <AppButton type="submit" variant="secondary">Terapkan Filter</AppButton>
                                <Link
                                    v-if="hasActiveFilter"
                                    href="/blood-units"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 hover:bg-zinc-100"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('blood_units.create')"
                        href="/blood-units/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700"
                    >
                        Tambah Kantong Darah
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex items-center justify-between">
                    <h2 class="text-base font-semibold text-zinc-900">Inventaris Kantong Darah (Urut FEFO)</h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ units.from ?? 0 }}–{{ units.to ?? 0 }} dari {{ units.total }} kantong
                    </p>
                </div>

                <div
                    v-if="units.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center text-sm text-zinc-700"
                >
                    Belum ada kantong darah yang sesuai dengan filter.
                </div>

                <div v-else class="table-wrapper">
                    <table class="w-full min-w-[54rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th class="px-4 py-3">Nomor Kantong</th>
                                <th class="px-4 py-3">Golongan &amp; Komponen</th>
                                <th class="px-4 py-3">Penyimpanan</th>
                                <th class="px-4 py-3">Retur PMI &amp; Kedaluwarsa</th>
                                <th class="px-4 py-3">Status</th>
                                <th class="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-200">
                            <tr v-for="unit in units.data" :key="unit.id" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top">
                                    <Link
                                        :href="`/blood-units/${unit.id}`"
                                        class="font-mono text-xs font-semibold text-red-700 hover:underline"
                                    >
                                        {{ unit.bag_number }} ({{ unit.division_code }})
                                    </Link>
                                    <p class="mt-0.5 text-xs font-normal text-zinc-600">
                                        {{ unit.supplier?.name ?? '—' }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top">
                                    <span class="rounded bg-red-100 px-2 py-0.5 text-xs font-bold text-red-800">
                                        {{ formatBloodGroup(unit.abo_group, unit.rhesus) }}
                                    </span>
                                    <span class="ml-2 font-semibold text-zinc-900">
                                        {{ unit.blood_component?.code ?? '—' }}
                                    </span>
                                    <p class="mt-1 text-xs text-zinc-600">{{ unit.volume_ml }} mL</p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-xs text-zinc-700">
                                    <p class="font-medium text-zinc-900">{{ unit.storage?.name ?? '—' }}</p>
                                    <p v-if="unit.shelf_position" class="text-zinc-500">{{ unit.shelf_position }}</p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-xs">
                                    <p class="font-medium text-zinc-800">
                                        Retur: {{ formatDate(unit.return_due_date) }}
                                    </p>
                                    <p class="mt-0.5 text-zinc-600">Exp: {{ formatTimestamp(unit.expires_at) }}</p>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getBloodUnitStatusMeta(unit.status).badgeClass"
                                    >
                                        {{ getBloodUnitStatusMeta(unit.status).label }}
                                    </span>
                                </td>
                                <td class="px-4 py-3.5 align-top text-right">
                                    <Link
                                        :href="`/blood-units/${unit.id}`"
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
                    v-if="units.last_page > 1"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">Halaman {{ units.current_page }} dari {{ units.last_page }}</p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in units.links" :key="index">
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
