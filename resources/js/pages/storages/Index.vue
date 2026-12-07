<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import {
    getStorageStatusMeta,
    getStorageTypeMeta,
    STORAGE_STATUS_OPTIONS,
    STORAGE_TYPE_OPTIONS,
} from '@/lib/storageTypes';
import type { LocationOption, Paginated, Storage, StorageFilters, StorageStatus, StorageType } from '@/types';

const props = defineProps<{
    storages: Paginated<Storage>;
    filters: StorageFilters;
    locations: LocationOption[];
}>();

const { can } = useAuth();

const searchQuery = ref(props.filters.search ?? '');
const locationFilter = ref<string>(props.filters.location_id ?? '');
const typeFilter = ref<StorageType | ''>(props.filters.type ?? '');
const statusFilter = ref<StorageStatus | ''>(props.filters.status ?? '');
const isLoadingList = ref(false);
const pendingDelete = ref<Storage | null>(null);
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const hasActiveFilter = computed(() =>
    Boolean(props.filters.search || props.filters.location_id || props.filters.type || props.filters.status),
);

watch(
    () => props.filters,
    (value) => {
        searchQuery.value = value.search ?? '';
        locationFilter.value = value.location_id ?? '';
        typeFilter.value = value.type ?? '';
        statusFilter.value = value.status ?? '';
    },
    { deep: true },
);

function submitFilters() {
    const query: Record<string, string> = {};
    const trimmed = searchQuery.value.trim();
    if (trimmed) query.search = trimmed;
    if (locationFilter.value) query.location_id = locationFilter.value;
    if (typeFilter.value) query.type = typeFilter.value;
    if (statusFilter.value) query.status = statusFilter.value;

    router.get('/storages', query, {
        preserveState: true,
        replace: true,
    });
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}

function openDeleteDialog(storage: Storage) {
    pendingDelete.value = storage;
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    const target = pendingDelete.value;
    if (!target || deleting.value) return;

    deleting.value = true;
    router.delete(`/storages/${target.id}`, {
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
        if (visit.method === 'get' && visit.url.pathname === '/storages') {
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

    let cleanupPointer: (() => void) | undefined;
    if (!('closedBy' in HTMLDialogElement.prototype)) {
        const isOutside = (event: PointerEvent) => {
            const rect = dialog.getBoundingClientRect();
            return (
                event.clientX < rect.left ||
                event.clientX > rect.right ||
                event.clientY < rect.top ||
                event.clientY > rect.bottom
            );
        };

        let pressedOutside = false;
        const onPointerDown = (event: PointerEvent) => {
            pressedOutside = isOutside(event);
        };
        const onPointerUp = (event: PointerEvent) => {
            if (pressedOutside && isOutside(event)) {
                dialog.close();
            }
        };

        dialog.addEventListener('pointerdown', onPointerDown);
        dialog.addEventListener('pointerup', onPointerUp);
        cleanupPointer = () => {
            dialog.removeEventListener('pointerdown', onPointerDown);
            dialog.removeEventListener('pointerup', onPointerUp);
        };
    }

    cleanupDialogListeners = () => {
        dialog.removeEventListener('close', onClose);
        cleanupPointer?.();
    };
});

onUnmounted(() => {
    removeStartListener?.();
    removeFinishListener?.();
    cleanupDialogListeners?.();
});
</script>

<template>
    <Head title="Data Penyimpanan" />

    <AppLayout
        title="Data Penyimpanan"
        subtitle="Kelola chiller, cool box, freezer, dan unit penyimpanan darah beserta lokasinya"
    >
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/storages"
                            method="get"
                            class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:flex lg:flex-wrap lg:items-end"
                            @submit.prevent="submitFilters"
                        >
                            <div class="sm:col-span-2 lg:min-w-64 lg:flex-1">
                                <label for="storage-search" class="sr-only">Cari penyimpanan</label>
                                <input
                                    id="storage-search"
                                    v-model="searchQuery"
                                    name="search"
                                    type="search"
                                    spellcheck="false"
                                    autocapitalize="none"
                                    autocorrect="off"
                                    enterkeyhint="search"
                                    maxlength="100"
                                    placeholder="Cari nama atau deskripsi unit penyimpanan..."
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                            </div>

                            <div class="lg:w-48">
                                <label for="storage-filter-location" class="sr-only">Filter lokasi</label>
                                <select
                                    id="storage-filter-location"
                                    v-model="locationFilter"
                                    name="location_id"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                >
                                    <option value="">Semua Lokasi</option>
                                    <option v-for="location in locations" :key="location.id" :value="location.id">
                                        {{ location.name }}
                                    </option>
                                </select>
                            </div>

                            <div class="lg:w-52">
                                <label for="storage-filter-type" class="sr-only">Filter tipe penyimpanan</label>
                                <select
                                    id="storage-filter-type"
                                    v-model="typeFilter"
                                    name="type"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                >
                                    <option value="">Semua Tipe</option>
                                    <option
                                        v-for="option in STORAGE_TYPE_OPTIONS"
                                        :key="option.value"
                                        :value="option.value"
                                    >
                                        {{ option.label }}
                                    </option>
                                </select>
                            </div>

                            <div class="lg:w-44">
                                <label for="storage-filter-status" class="sr-only">Filter status alat</label>
                                <select
                                    id="storage-filter-status"
                                    v-model="statusFilter"
                                    name="status"
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                >
                                    <option value="">Semua Status</option>
                                    <option
                                        v-for="option in STORAGE_STATUS_OPTIONS"
                                        :key="option.value"
                                        :value="option.value"
                                    >
                                        {{ option.label }}
                                    </option>
                                </select>
                            </div>

                            <div class="flex items-center gap-2">
                                <AppButton type="submit" variant="secondary" :loading="isLoadingList"
                                    >Terapkan</AppButton
                                >
                                <Link
                                    v-if="hasActiveFilter"
                                    href="/storages"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('storages.create')"
                        href="/storages/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 hover:shadow-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4">
                            <path
                                d="M10.75 4.75a.75.75 0 0 0-1.5 0v4.5h-4.5a.75.75 0 0 0 0 1.5h4.5v4.5a.75.75 0 0 0 1.5 0v-4.5h4.5a.75.75 0 0 0 0-1.5h-4.5v-4.5Z"
                            />
                        </svg>
                        Tambah Penyimpanan
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                    <h2 id="storages-table-caption" class="text-base font-semibold text-zinc-900">
                        Daftar Unit Penyimpanan
                    </h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ storages.from ?? 0 }}–{{ storages.to ?? 0 }} dari {{ storages.total }} data
                    </p>
                </div>

                <div
                    v-if="!isLoadingList && storages.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center"
                >
                    <p class="text-sm font-medium text-zinc-800">
                        {{
                            hasActiveFilter
                                ? 'Tidak ada unit penyimpanan yang sesuai dengan filter saat ini.'
                                : 'Belum ada data unit penyimpanan yang tercatat.'
                        }}
                    </p>
                    <p class="mt-1 text-xs text-zinc-600">
                        {{
                            hasActiveFilter
                                ? 'Coba ubah kata kunci atau reset filter lokasi dan tipe.'
                                : 'Mulai dengan menambahkan chiller, cool box, freezer, atau unit lainnya.'
                        }}
                    </p>
                    <div class="mt-5 flex justify-center gap-3">
                        <Link
                            v-if="hasActiveFilter"
                            href="/storages"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                        >
                            Tampilkan Semua
                        </Link>
                        <Link
                            v-if="can('storages.create')"
                            href="/storages/create"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                        >
                            Tambah Penyimpanan
                        </Link>
                    </div>
                </div>

                <div
                    v-else
                    tabindex="0"
                    role="region"
                    aria-labelledby="storages-table-caption"
                    class="table-wrapper focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <span v-if="isLoadingList" role="status" class="sr-only">Memuat data unit penyimpanan...</span>
                    <table class="w-full min-w-[44rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th scope="col" class="px-4 py-3">Unit Penyimpanan</th>
                                <th scope="col" class="px-4 py-3">Tipe &amp; Suhu Target</th>
                                <th scope="col" class="px-4 py-3">Kapasitas &amp; Status</th>
                                <th scope="col" class="px-4 py-3">Lokasi</th>
                                <th scope="col" class="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody v-if="isLoadingList" aria-hidden="true" class="divide-y divide-zinc-200">
                            <tr v-for="rowIndex in 5" :key="`skeleton-${rowIndex}`">
                                <th scope="row" class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-4 w-44" />
                                    <AppSkeleton class="mt-2 h-3 w-56" />
                                </th>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-6 w-32 rounded-full" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-6 w-24 rounded-full" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-4 w-36" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex justify-end gap-2">
                                        <AppSkeleton class="h-9 w-14 rounded-lg" />
                                        <AppSkeleton class="h-9 w-12 rounded-lg" />
                                        <AppSkeleton class="h-9 w-14 rounded-lg" />
                                    </div>
                                </td>
                            </tr>
                        </tbody>
                        <tbody v-else class="divide-y divide-zinc-200">
                            <tr v-for="storage in storages.data" :key="storage.id" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top font-semibold text-zinc-900">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <Link
                                            :href="`/storages/${storage.id}`"
                                            class="text-zinc-900 underline-offset-4 hover:text-red-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                        >
                                            {{ storage.name }}
                                        </Link>
                                        <span
                                            v-if="storage.code"
                                            class="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] font-medium text-zinc-700"
                                        >
                                            {{ storage.code }}
                                        </span>
                                    </div>
                                    <p
                                        v-if="storage.description"
                                        class="mt-0.5 line-clamp-2 max-w-sm text-xs font-normal text-zinc-600"
                                    >
                                        {{ storage.description }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getStorageTypeMeta(storage.type).badgeClass"
                                    >
                                        {{ getStorageTypeMeta(storage.type).label }}
                                    </span>
                                    <p
                                        v-if="storage.min_temp_c !== null && storage.max_temp_c !== null"
                                        class="mt-1 font-mono text-xs text-zinc-600"
                                    >
                                        {{ storage.min_temp_c }}°C s.d. {{ storage.max_temp_c }}°C
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getStorageStatusMeta(storage.status).badgeClass"
                                    >
                                        <span
                                            class="size-1.5 rounded-full"
                                            :class="getStorageStatusMeta(storage.status).dotClass"
                                            aria-hidden="true"
                                        />
                                        {{ getStorageStatusMeta(storage.status).label }}
                                    </span>
                                    <p v-if="storage.capacity" class="mt-1 text-xs text-zinc-600">
                                        Maks {{ storage.capacity }} kantong
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <Link
                                        v-if="storage.location"
                                        :href="`/locations/${storage.location.id}`"
                                        class="font-medium text-zinc-800 underline-offset-4 hover:text-red-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                    >
                                        {{ storage.location.name }}
                                    </Link>
                                    <span v-else class="break-all font-mono text-xs text-zinc-500">{{
                                        storage.location_id
                                    }}</span>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex flex-wrap items-center justify-end gap-2">
                                        <Link
                                            :href="`/storages/${storage.id}`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                        >
                                            Detail
                                        </Link>
                                        <Link
                                            v-if="can('storages.update')"
                                            :href="`/storages/${storage.id}/edit`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-sky-200 bg-sky-50 px-3 py-1.5 text-xs font-medium text-sky-800 transition hover:bg-sky-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-700"
                                        >
                                            Ubah
                                        </Link>
                                        <button
                                            v-if="can('storages.delete')"
                                            type="button"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 transition hover:bg-red-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                                            @click="openDeleteDialog(storage)"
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
                    v-if="storages.last_page > 1"
                    aria-label="Navigasi halaman data penyimpanan"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">
                        Halaman {{ storages.current_page }} dari {{ storages.last_page }}
                    </p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in storages.links" :key="index">
                            <Link
                                v-if="link.url"
                                :href="link.url"
                                :aria-current="link.active ? 'page' : undefined"
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg px-3 py-1.5 text-xs font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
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
            aria-labelledby="delete-storage-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-storage-title" class="text-lg font-semibold text-zinc-900">Hapus unit penyimpanan?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Unit
                <span class="font-semibold text-zinc-900">{{ pendingDelete?.name }}</span>
                akan dihapus secara permanen dan tidak dapat dikembalikan.
            </p>
            <form method="dialog" class="mt-6 flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                <button
                    type="submit"
                    value="cancel"
                    autofocus
                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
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
