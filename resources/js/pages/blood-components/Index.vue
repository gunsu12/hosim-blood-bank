<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getStorageTypeMeta, STORAGE_TYPE_OPTIONS } from '@/lib/storageTypes';
import type { BloodComponent, BloodComponentFilters, Paginated, StorageType } from '@/types';

const props = defineProps<{
    components: Paginated<BloodComponent>;
    filters: BloodComponentFilters;
}>();

const { can } = useAuth();

const searchQuery = ref(props.filters.search ?? '');
const storageTypeFilter = ref<StorageType | ''>(props.filters.required_storage_type ?? '');
const activeFilter = ref<string>(
    props.filters.is_active === null || props.filters.is_active === undefined ? '' : String(props.filters.is_active),
);
const isLoadingList = ref(false);
const pendingDelete = ref<BloodComponent | null>(null);
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const hasActiveFilter = computed(() =>
    Boolean(props.filters.search || props.filters.required_storage_type || props.filters.is_active !== null),
);

watch(
    () => props.filters,
    (value) => {
        searchQuery.value = value.search ?? '';
        storageTypeFilter.value = value.required_storage_type ?? '';
        activeFilter.value = value.is_active === null || value.is_active === undefined ? '' : String(value.is_active);
    },
    { deep: true },
);

function submitFilters() {
    const query: Record<string, string> = {};
    const trimmed = searchQuery.value.trim();
    if (trimmed) query.search = trimmed;
    if (storageTypeFilter.value) query.required_storage_type = storageTypeFilter.value;
    if (activeFilter.value) query.is_active = activeFilter.value;

    router.get('/blood-components', query, {
        preserveState: true,
        replace: true,
    });
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}

function openDeleteDialog(component: BloodComponent) {
    pendingDelete.value = component;
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    const target = pendingDelete.value;
    if (!target || deleting.value) return;

    deleting.value = true;
    router.delete(`/blood-components/${target.id}`, {
        preserveScroll: true,
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close('deleted');
            pendingDelete.value = null;
        },
    });
}

let cleanupDialogListeners: (() => void) | undefined;
let removeStartListener: (() => void) | undefined;
let removeFinishListener: (() => void) | undefined;

onMounted(() => {
    removeStartListener = router.on('start', (event) => {
        const visit = event.detail.visit;
        if (visit.method === 'get' && visit.url.pathname === '/blood-components') {
            isLoadingList.value = true;
        }
    });

    removeFinishListener = router.on('finish', () => {
        isLoadingList.value = false;
    });

    const dialog = deleteDialogRef.value;
    if (!dialog) return;

    const onClose = () => {
        dialog.returnValue = '';
        if (!deleting.value) {
            pendingDelete.value = null;
        }
    };

    dialog.addEventListener('close', onClose);

    cleanupDialogListeners = () => {
        dialog.removeEventListener('close', onClose);
    };
});

onUnmounted(() => {
    removeStartListener?.();
    removeFinishListener?.();
    cleanupDialogListeners?.();
});
</script>

<template>
    <Head title="Master Komponen Darah" />

    <AppLayout
        title="Komponen Darah"
        subtitle="Kelola referensi komponen darah (WB, PRC, TC, FFP), suhu simpan, masa simpan, dan kebijakan retur"
    >
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/blood-components"
                            method="get"
                            class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:flex lg:flex-wrap lg:items-end"
                            @submit.prevent="submitFilters"
                        >
                            <div class="sm:col-span-2 lg:min-w-60 lg:flex-1">
                                <label for="component-search" class="sr-only">Cari komponen darah</label>
                                <input
                                    id="component-search"
                                    v-model="searchQuery"
                                    name="search"
                                    type="search"
                                    maxlength="100"
                                    placeholder="Cari kode (PRC, TC), nama, atau kode ISBT..."
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                            </div>

                            <div class="lg:w-52">
                                <label for="component-filter-storage" class="sr-only">Filter penyimpanan wajib</label>
                                <select
                                    id="component-filter-storage"
                                    v-model="storageTypeFilter"
                                    name="required_storage_type"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                >
                                    <option value="">Semua Penyimpanan</option>
                                    <option
                                        v-for="option in STORAGE_TYPE_OPTIONS"
                                        :key="option.value"
                                        :value="option.value"
                                    >
                                        {{ option.label }}
                                    </option>
                                </select>
                            </div>

                            <div class="lg:w-40">
                                <label for="component-filter-active" class="sr-only">Filter status</label>
                                <select
                                    id="component-filter-active"
                                    v-model="activeFilter"
                                    name="is_active"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                >
                                    <option value="">Semua Status</option>
                                    <option value="true">Aktif</option>
                                    <option value="false">Nonaktif</option>
                                </select>
                            </div>

                            <div class="flex items-center gap-2">
                                <AppButton type="submit" variant="secondary" :loading="isLoadingList"
                                    >Terapkan</AppButton
                                >
                                <Link
                                    v-if="hasActiveFilter"
                                    href="/blood-components"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('blood_components.create')"
                        href="/blood-components/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 hover:shadow-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                    >
                        Tambah Komponen
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                    <h2 id="components-table-caption" class="text-base font-semibold text-zinc-900">
                        Daftar Komponen Darah
                    </h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ components.from ?? 0 }}–{{ components.to ?? 0 }} dari {{ components.total }} data
                    </p>
                </div>

                <div
                    v-if="!isLoadingList && components.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center"
                >
                    <p class="text-sm font-medium text-zinc-800">
                        {{
                            hasActiveFilter
                                ? 'Tidak ada komponen darah yang sesuai dengan filter.'
                                : 'Belum ada data komponen darah yang tercatat.'
                        }}
                    </p>
                    <p class="mt-1 text-xs text-zinc-600">
                        Tambahkan komponen secara manual atau jalankan seeder standar PMI.
                    </p>
                </div>

                <div v-else tabindex="0" role="region" aria-labelledby="components-table-caption" class="table-wrapper">
                    <table class="w-full min-w-[48rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th scope="col" class="px-4 py-3">Komponen</th>
                                <th scope="col" class="px-4 py-3">Penyimpanan &amp; Suhu</th>
                                <th scope="col" class="px-4 py-3">Masa Simpan &amp; Retur</th>
                                <th scope="col" class="px-4 py-3">Status</th>
                                <th scope="col" class="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody v-if="isLoadingList" aria-hidden="true" class="divide-y divide-zinc-200">
                            <tr v-for="rowIndex in 5" :key="`skeleton-${rowIndex}`">
                                <td class="px-4 py-3.5"><AppSkeleton class="h-4 w-48" /></td>
                                <td class="px-4 py-3.5"><AppSkeleton class="h-6 w-36 rounded-full" /></td>
                                <td class="px-4 py-3.5"><AppSkeleton class="h-4 w-28" /></td>
                                <td class="px-4 py-3.5"><AppSkeleton class="h-5 w-16 rounded-full" /></td>
                                <td class="px-4 py-3.5"><AppSkeleton class="ml-auto h-9 w-36" /></td>
                            </tr>
                        </tbody>
                        <tbody v-else class="divide-y divide-zinc-200">
                            <tr v-for="component in components.data" :key="component.id" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top font-semibold text-zinc-900">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <span
                                            class="rounded bg-red-50 px-2 py-0.5 font-mono text-xs font-bold text-red-700 ring-1 ring-red-200"
                                        >
                                            {{ component.code }}
                                        </span>
                                        <Link
                                            :href="`/blood-components/${component.id}`"
                                            class="text-zinc-900 underline-offset-4 hover:text-red-700 hover:underline"
                                        >
                                            {{ component.name }}
                                        </Link>
                                    </div>
                                    <p v-if="component.isbt_code" class="mt-1 font-mono text-[11px] text-zinc-500">
                                        ISBT 128: {{ component.isbt_code }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getStorageTypeMeta(component.required_storage_type).badgeClass"
                                    >
                                        {{ getStorageTypeMeta(component.required_storage_type).label }}
                                    </span>
                                    <p class="mt-1 font-mono text-xs text-zinc-600">
                                        {{ component.min_temp_c }}°C s.d. {{ component.max_temp_c }}°C
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p class="font-medium text-zinc-900">
                                        {{ component.default_shelf_life_days }} hari
                                        <span
                                            v-if="component.default_volume_ml"
                                            class="text-xs font-normal text-zinc-500"
                                        >
                                            ({{ component.default_volume_ml }} mL)
                                        </span>
                                    </p>
                                    <p class="mt-0.5 text-xs text-zinc-600">
                                        {{ component.is_returnable ? 'Bisa diretur ke PMI' : 'Tidak ikut retur' }}
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="
                                            component.is_active
                                                ? 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200'
                                                : 'bg-zinc-100 text-zinc-700 ring-1 ring-zinc-200'
                                        "
                                    >
                                        {{ component.is_active ? 'Aktif' : 'Nonaktif' }}
                                    </span>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex flex-wrap items-center justify-end gap-2">
                                        <Link
                                            :href="`/blood-components/${component.id}`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100"
                                        >
                                            Detail
                                        </Link>
                                        <Link
                                            v-if="can('blood_components.update')"
                                            :href="`/blood-components/${component.id}/edit`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-sky-200 bg-sky-50 px-3 py-1.5 text-xs font-medium text-sky-800 transition hover:bg-sky-100"
                                        >
                                            Ubah
                                        </Link>
                                        <button
                                            v-if="can('blood_components.delete')"
                                            type="button"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 transition hover:bg-red-100"
                                            @click="openDeleteDialog(component)"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <nav
                    v-if="components.last_page > 1"
                    aria-label="Navigasi halaman komponen darah"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">
                        Halaman {{ components.current_page }} dari {{ components.last_page }}
                    </p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in components.links" :key="index">
                            <Link
                                v-if="link.url"
                                :href="link.url"
                                :aria-current="link.active ? 'page' : undefined"
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg px-3 py-1.5 text-xs font-medium transition"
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

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-component-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-component-title" class="text-lg font-semibold text-zinc-900">Hapus komponen darah?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Komponen
                <span class="font-semibold text-zinc-900">{{ pendingDelete?.name }} ({{ pendingDelete?.code }})</span>
                akan dihapus secara permanen.
            </p>
            <form method="dialog" class="mt-6 flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                <button
                    type="submit"
                    value="cancel"
                    autofocus
                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100"
                >
                    Batal
                </button>
                <AppButton type="button" variant="primary" :loading="deleting" @click="confirmDelete">
                    {{ deleting ? 'Menghapus...' : 'Ya, Hapus' }}
                </AppButton>
            </form>
        </dialog>
    </AppLayout>
</template>
