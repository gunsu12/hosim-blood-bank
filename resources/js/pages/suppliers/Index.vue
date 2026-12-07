<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getSupplierTypeMeta, SUPPLIER_TYPE_OPTIONS } from '@/lib/supplierTypes';
import type { Paginated, Supplier, SupplierFilters, SupplierType } from '@/types';

const props = defineProps<{
    suppliers: Paginated<Supplier>;
    filters: SupplierFilters;
}>();

const { can } = useAuth();

const searchQuery = ref(props.filters.search ?? '');
const supplierTypeFilter = ref<SupplierType | ''>(props.filters.supplier_type ?? '');
const isLoadingList = ref(false);
const pendingDelete = ref<Supplier | null>(null);
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const hasActiveFilter = computed(() => Boolean(props.filters.search || props.filters.supplier_type));

watch(
    () => props.filters,
    (value) => {
        searchQuery.value = value.search ?? '';
        supplierTypeFilter.value = value.supplier_type ?? '';
    },
    { deep: true },
);

function submitSearch() {
    const query: Record<string, string> = {};
    const trimmed = searchQuery.value.trim();
    if (trimmed) query.search = trimmed;
    if (supplierTypeFilter.value) query.supplier_type = supplierTypeFilter.value;

    router.get('/suppliers', query, {
        preserveState: true,
        replace: true,
    });
}

function isSafeHttpUrl(rawUrl: string | null): boolean {
    if (!rawUrl) return false;
    try {
        const parsed = new URL(rawUrl);
        return parsed.protocol === 'http:' || parsed.protocol === 'https:';
    } catch {
        return false;
    }
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}

function openDeleteDialog(supplier: Supplier) {
    pendingDelete.value = supplier;
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    const target = pendingDelete.value;
    if (!target || deleting.value) return;

    deleting.value = true;
    router.delete(`/suppliers/${target.uuid}`, {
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
        if (visit.method === 'get' && visit.url.pathname === '/suppliers') {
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
    <Head title="Data Asal Darah" />

    <AppLayout title="Data Asal Darah" subtitle="Kelola daftar instansi atau unit penyedia stok darah">
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/suppliers"
                            method="get"
                            class="flex flex-col gap-3 sm:flex-row sm:items-center"
                            @submit.prevent="submitSearch"
                        >
                            <div class="flex flex-1 flex-col gap-3 sm:flex-row sm:items-center">
                                <label for="supplier-search" class="sr-only">Cari asal darah</label>
                                <input
                                    id="supplier-search"
                                    v-model="searchQuery"
                                    name="search"
                                    type="search"
                                    spellcheck="false"
                                    autocapitalize="none"
                                    autocorrect="off"
                                    enterkeyhint="search"
                                    maxlength="100"
                                    placeholder="Cari nama, kode FIN, lokasi, nomor PKS, atau kontak..."
                                    class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 sm:max-w-md"
                                />
                                <label for="supplier-filter-type" class="sr-only">Filter jenis penyedia</label>
                                <select
                                    id="supplier-filter-type"
                                    v-model="supplierTypeFilter"
                                    name="supplier_type"
                                    class="block min-h-11 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 sm:w-48"
                                >
                                    <option value="">Semua Jenis</option>
                                    <option
                                        v-for="option in SUPPLIER_TYPE_OPTIONS"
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
                                    href="/suppliers"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('suppliers.create')"
                        href="/suppliers/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 hover:shadow-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4">
                            <path
                                d="M10.75 4.75a.75.75 0 0 0-1.5 0v4.5h-4.5a.75.75 0 0 0 0 1.5h4.5v4.5a.75.75 0 0 0 1.5 0v-4.5h4.5a.75.75 0 0 0 0-1.5h-4.5v-4.5Z"
                            />
                        </svg>
                        Tambah Asal Darah
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                    <h2 id="suppliers-table-caption" class="text-base font-semibold text-zinc-900">
                        Daftar Asal Darah
                    </h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ suppliers.from ?? 0 }}–{{ suppliers.to ?? 0 }} dari {{ suppliers.total }} data
                    </p>
                </div>

                <div
                    v-if="!isLoadingList && suppliers.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center"
                >
                    <p class="text-sm font-medium text-zinc-800">
                        {{
                            hasActiveFilter
                                ? 'Tidak ada data asal darah yang sesuai dengan filter saat ini.'
                                : 'Belum ada data asal darah yang tercatat.'
                        }}
                    </p>
                    <p class="mt-1 text-xs text-zinc-600">
                        {{
                            hasActiveFilter
                                ? 'Coba ubah kata kunci pencarian atau reset filter.'
                                : 'Mulai dengan menambahkan instansi atau unit penyedia darah.'
                        }}
                    </p>
                    <div class="mt-5 flex justify-center gap-3">
                        <Link
                            v-if="hasActiveFilter"
                            href="/suppliers"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                        >
                            Tampilkan Semua
                        </Link>
                        <Link
                            v-if="can('suppliers.create')"
                            href="/suppliers/create"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                        >
                            Tambah Asal Darah
                        </Link>
                    </div>
                </div>

                <div
                    v-else
                    tabindex="0"
                    role="region"
                    aria-labelledby="suppliers-table-caption"
                    class="table-wrapper focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <span v-if="isLoadingList" role="status" class="sr-only">Memuat data asal darah...</span>
                    <table class="supplier-table w-full min-w-[44rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th scope="col" class="px-4 py-3">Nama Asal Darah</th>
                                <th scope="col" class="px-4 py-3">Lokasi</th>
                                <th scope="col" class="px-4 py-3">Status &amp; PKS</th>
                                <th scope="col" class="px-4 py-3">Kontak</th>
                                <th scope="col" class="px-4 py-3">Email &amp; Situs</th>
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
                                    <AppSkeleton class="h-4 w-36" />
                                    <AppSkeleton class="mt-1.5 h-4 w-24" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-5 w-16 rounded-full" />
                                    <AppSkeleton class="mt-1.5 h-3 w-28" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-4 w-28" />
                                    <AppSkeleton class="mt-1.5 h-3 w-24" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-3.5 w-36" />
                                    <AppSkeleton class="mt-1.5 h-3.5 w-28" />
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
                            <tr v-for="supplier in suppliers.data" :key="supplier.uuid" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top font-semibold text-zinc-900">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <Link
                                            :href="`/suppliers/${supplier.uuid}`"
                                            class="text-zinc-900 underline-offset-4 hover:text-red-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                        >
                                            {{ supplier.name }}
                                        </Link>
                                        <span
                                            class="inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-medium"
                                            :class="getSupplierTypeMeta(supplier.supplier_type).badgeClass"
                                        >
                                            {{ getSupplierTypeMeta(supplier.supplier_type).label }}
                                        </span>
                                    </div>
                                    <p
                                        v-if="supplier.facility_code"
                                        class="mt-0.5 font-mono text-[11px] font-medium text-zinc-600"
                                    >
                                        FIN: {{ supplier.facility_code }}
                                    </p>
                                    <p class="mt-0.5 line-clamp-2 max-w-xs text-xs font-normal text-zinc-600">
                                        {{ supplier.addresses }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p class="font-medium text-zinc-800">{{ supplier.location }}</p>
                                    <p
                                        v-if="supplier.village_code"
                                        class="mt-0.5 inline-block rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] text-zinc-600"
                                    >
                                        Kode: {{ supplier.village_code }}
                                    </p>
                                    <p
                                        v-if="supplier.latitude && supplier.longitude"
                                        class="mt-0.5 font-mono text-xs text-zinc-500"
                                    >
                                        {{ supplier.latitude }}, {{ supplier.longitude }}
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="
                                            supplier.is_active
                                                ? 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200'
                                                : 'bg-zinc-100 text-zinc-700 ring-1 ring-zinc-200'
                                        "
                                    >
                                        <span
                                            class="size-1.5 rounded-full"
                                            :class="supplier.is_active ? 'bg-emerald-600' : 'bg-zinc-500'"
                                            aria-hidden="true"
                                        />
                                        {{ supplier.is_active ? 'Aktif' : 'Nonaktif' }}
                                    </span>
                                    <p
                                        v-if="supplier.is_active && supplier.pks_number"
                                        class="mt-1 font-mono text-xs text-zinc-700"
                                    >
                                        PKS: {{ supplier.pks_number }}
                                    </p>
                                    <p v-if="supplier.default_retention_days" class="mt-0.5 text-xs text-zinc-600">
                                        Retur maks {{ supplier.default_retention_days }} hari
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p v-if="supplier.contact_person" class="font-medium text-zinc-800">
                                        {{ supplier.contact_person }}
                                    </p>
                                    <p v-if="supplier.call_center" class="text-xs text-zinc-600">
                                        Telp: {{ supplier.call_center }}
                                    </p>
                                    <p v-if="supplier.whatsapp" class="text-xs text-zinc-600">
                                        WA: {{ supplier.whatsapp }}
                                    </p>
                                    <p
                                        v-if="!supplier.contact_person && !supplier.call_center && !supplier.whatsapp"
                                        class="text-xs text-zinc-400"
                                    >
                                        —
                                    </p>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <p v-if="supplier.email" class="break-all text-xs text-zinc-700">
                                        {{ supplier.email }}
                                    </p>
                                    <a
                                        v-if="isSafeHttpUrl(supplier.website)"
                                        :href="supplier.website!"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="mt-0.5 inline-block max-w-48 truncate text-xs font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                                    >
                                        {{ supplier.website }}
                                    </a>
                                    <p v-else-if="supplier.website" class="mt-0.5 text-xs text-zinc-600">
                                        {{ supplier.website }}
                                    </p>
                                    <p v-if="!supplier.email && !supplier.website" class="text-xs text-zinc-400">—</p>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex flex-wrap items-center justify-end gap-2">
                                        <Link
                                            :href="`/suppliers/${supplier.uuid}`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                        >
                                            Detail
                                        </Link>
                                        <Link
                                            v-if="can('suppliers.update')"
                                            :href="`/suppliers/${supplier.uuid}/edit`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-sky-200 bg-sky-50 px-3 py-1.5 text-xs font-medium text-sky-800 transition hover:bg-sky-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-700"
                                        >
                                            Ubah
                                        </Link>
                                        <button
                                            v-if="can('suppliers.delete')"
                                            type="button"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 transition hover:bg-red-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                                            @click="openDeleteDialog(supplier)"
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
                    v-if="suppliers.last_page > 1"
                    aria-label="Navigasi halaman data asal darah"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">
                        Halaman {{ suppliers.current_page }} dari {{ suppliers.last_page }}
                    </p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in suppliers.links" :key="index">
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
            aria-labelledby="delete-supplier-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-supplier-title" class="text-lg font-semibold text-zinc-900">Hapus data asal darah?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Data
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
