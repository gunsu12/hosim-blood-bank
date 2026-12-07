<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getSupplierTypeMeta } from '@/lib/supplierTypes';
import type { RegionHierarchy, Supplier } from '@/types';

const props = defineProps<{
    supplier: Supplier;
    region: RegionHierarchy;
}>();

const { can } = useAuth();
const typeMeta = computed(() => getSupplierTypeMeta(props.supplier.supplier_type));

const deleting = ref(false);
const isLoadingPage = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const safeWebsiteUrl = computed(() => {
    const raw = props.supplier.website;
    if (!raw) return null;
    try {
        const parsed = new URL(raw);
        return parsed.protocol === 'http:' || parsed.protocol === 'https:' ? parsed.toString() : null;
    } catch {
        return null;
    }
});

const safeMailtoUrl = computed(() => {
    const raw = props.supplier.email?.trim();
    if (!raw) return null;
    return /^[^\s?&#<>]+@[^\s?&#<>]+$/.test(raw) ? `mailto:${raw}` : null;
});

const googleMapsUrl = computed(() => {
    const lat = props.supplier.latitude?.trim();
    const lng = props.supplier.longitude?.trim();
    if (!lat || !lng) return null;
    if (Number.isNaN(Number(lat)) || Number.isNaN(Number(lng))) return null;
    return `https://www.google.com/maps?q=${encodeURIComponent(`${lat},${lng}`)}`;
});

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', {
        dateStyle: 'medium',
        timeStyle: 'short',
    });
}

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    const date = new Date(`${raw}T00:00:00`);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleDateString('id-ID', { dateStyle: 'medium' });
}

function openDeleteDialog() {
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    if (deleting.value) return;

    deleting.value = true;
    router.delete(`/suppliers/${props.supplier.uuid}`, {
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close('deleted');
        },
    });
}

let cleanupDialogListeners: (() => void) | undefined;
let removeStartListener: (() => void) | undefined;
let removeFinishListener: (() => void) | undefined;

onMounted(() => {
    removeStartListener = router.on('start', (event) => {
        const visit = event.detail.visit;
        if (visit.method === 'get' && visit.url.pathname.startsWith('/suppliers')) {
            isLoadingPage.value = true;
        }
    });

    removeFinishListener = router.on('finish', () => {
        isLoadingPage.value = false;
    });

    const dialog = deleteDialogRef.value;
    if (!dialog) return;

    const onClose = () => {
        dialog.returnValue = '';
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
    <Head :title="supplier.name" />

    <AppLayout :title="supplier.name" :subtitle="supplier.location">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/suppliers"
                    class="inline-flex w-fit items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-4"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M12.5 15 7.5 10l5-5" />
                    </svg>
                    Kembali ke Daftar Asal Darah
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="can('suppliers.update')"
                        :href="`/suppliers/${supplier.uuid}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                    >
                        Ubah Data
                    </Link>
                    <AppButton v-if="can('suppliers.delete')" type="button" variant="primary" @click="openDeleteDialog">
                        Hapus Data
                    </AppButton>
                </div>
            </div>

            <div v-if="isLoadingPage" role="status" class="space-y-6">
                <span class="sr-only">Memuat halaman asal darah...</span>
                <div aria-hidden="true" class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <AppSkeleton class="h-5 w-40" />
                        <div class="mt-6 space-y-4">
                            <AppSkeleton class="h-4 w-3/4" />
                            <AppSkeleton class="h-4 w-2/3" />
                            <AppSkeleton class="h-4 w-full" />
                            <AppSkeleton class="h-12 w-full" />
                        </div>
                    </section>
                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <AppSkeleton class="h-5 w-44" />
                        <div class="mt-6 space-y-4">
                            <AppSkeleton class="h-4 w-1/2" />
                            <AppSkeleton class="h-4 w-2/5" />
                            <AppSkeleton class="h-4 w-2/5" />
                            <AppSkeleton class="h-4 w-3/4" />
                        </div>
                    </section>
                </div>
                <section aria-hidden="true" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <AppSkeleton class="h-5 w-56" />
                    <div class="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        <AppSkeleton class="h-10 w-full" />
                        <AppSkeleton class="h-10 w-full" />
                        <AppSkeleton class="h-10 w-full" />
                        <AppSkeleton class="h-10 w-full" />
                    </div>
                </section>
            </div>

            <template v-else>
                <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                            Informasi Instansi
                        </h2>
                        <dl class="mt-4 space-y-4 text-sm">
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">UUID</dt>
                                <dd class="mt-0.5 break-all font-mono text-xs text-zinc-800">{{ supplier.uuid }}</dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Nama Asal Darah</dt>
                                <dd class="mt-0.5 font-medium text-zinc-900">{{ supplier.name }}</dd>
                            </div>
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <div>
                                    <dt class="text-xs font-medium text-zinc-500">Jenis Penyedia</dt>
                                    <dd class="mt-1">
                                        <span
                                            class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                            :class="typeMeta.badgeClass"
                                        >
                                            {{ typeMeta.label }}
                                        </span>
                                    </dd>
                                </div>
                                <div>
                                    <dt class="text-xs font-medium text-zinc-500">Kode Fasilitas / FIN</dt>
                                    <dd class="mt-1 font-mono text-xs text-zinc-900">
                                        {{ supplier.facility_code ?? '—' }}
                                    </dd>
                                </div>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Lokasi / Wilayah</dt>
                                <dd class="mt-0.5 text-zinc-900">{{ supplier.location }}</dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Alamat Lengkap</dt>
                                <dd class="mt-0.5 whitespace-pre-line text-zinc-900">{{ supplier.addresses }}</dd>
                            </div>
                            <div class="grid grid-cols-1 gap-4 pt-1 sm:grid-cols-2">
                                <div>
                                    <dt class="text-xs font-medium text-zinc-500">Status Kerja Sama</dt>
                                    <dd class="mt-1">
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
                                    </dd>
                                </div>
                                <div>
                                    <dt class="text-xs font-medium text-zinc-500">Nomor PKS</dt>
                                    <dd class="mt-1 font-mono text-xs text-zinc-900">
                                        {{ supplier.is_active && supplier.pks_number ? supplier.pks_number : '—' }}
                                    </dd>
                                </div>
                                <div>
                                    <dt class="text-xs font-medium text-zinc-500">Masa Berlaku PKS</dt>
                                    <dd class="mt-1 text-zinc-900">
                                        {{ supplier.is_active ? formatDate(supplier.pks_valid_until) : '—' }}
                                    </dd>
                                </div>
                            </div>
                        </dl>
                    </section>

                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                            Kontak &amp; Kanal Digital
                        </h2>
                        <dl class="mt-4 space-y-4 text-sm">
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Contact Person</dt>
                                <dd class="mt-0.5 text-zinc-900">{{ supplier.contact_person ?? '—' }}</dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Call Center</dt>
                                <dd class="mt-0.5 text-zinc-900">{{ supplier.call_center ?? '—' }}</dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">WhatsApp</dt>
                                <dd class="mt-0.5 text-zinc-900">{{ supplier.whatsapp ?? '—' }}</dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Email</dt>
                                <dd class="mt-0.5 break-all text-zinc-900">
                                    <a
                                        v-if="safeMailtoUrl"
                                        :href="safeMailtoUrl"
                                        class="font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                                    >
                                        {{ supplier.email }}
                                    </a>
                                    <span v-else>{{ supplier.email ?? '—' }}</span>
                                </dd>
                            </div>
                            <div>
                                <dt class="text-xs font-medium text-zinc-500">Website</dt>
                                <dd class="mt-0.5 break-all text-zinc-900">
                                    <a
                                        v-if="safeWebsiteUrl"
                                        :href="safeWebsiteUrl"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                                    >
                                        {{ supplier.website }}
                                    </a>
                                    <span v-else>{{ supplier.website ?? '—' }}</span>
                                </dd>
                            </div>
                        </dl>
                    </section>
                </div>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Kebijakan Retur &amp; Rotasi Stok PKS
                    </h2>
                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Batas Lama Tinggal Default</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">
                                {{
                                    supplier.default_retention_days
                                        ? `${supplier.default_retention_days} hari sejak diterima`
                                        : '—'
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Minimal Sisa Umur Sebelum Kedaluwarsa</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">
                                {{
                                    supplier.default_return_before_expiry_days
                                        ? `${supplier.default_return_before_expiry_days} hari sebelum kedaluwarsa`
                                        : '—'
                                }}
                            </dd>
                        </div>
                        <div class="sm:col-span-2">
                            <dt class="text-xs font-medium text-zinc-500">Catatan Ketentuan Retur</dt>
                            <dd class="mt-0.5 whitespace-pre-line text-zinc-900">
                                {{ supplier.return_policy_notes ?? '—' }}
                            </dd>
                        </div>
                    </dl>
                </section>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <div
                        class="flex flex-col gap-3 border-b border-zinc-200 pb-3 sm:flex-row sm:items-center sm:justify-between"
                    >
                        <h2 class="text-base font-semibold text-zinc-900">Wilayah Administratif</h2>
                        <span
                            v-if="supplier.village_code"
                            class="inline-flex w-fit items-center rounded-md bg-zinc-100 px-2.5 py-1 font-mono text-xs font-medium text-zinc-800"
                        >
                            administrativeCode: {{ supplier.village_code }}
                        </span>
                    </div>

                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2 lg:grid-cols-4">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Provinsi</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                <template v-if="region.province">
                                    {{ region.province.name }}
                                    <span class="ml-1 font-mono text-xs text-zinc-500"
                                        >({{ region.province.code }})</span
                                    >
                                </template>
                                <span v-else>{{ supplier.province_code ?? '—' }}</span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Kabupaten / Kota</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                <template v-if="region.city">
                                    {{ region.city.name }}
                                    <span class="ml-1 font-mono text-xs text-zinc-500">({{ region.city.code }})</span>
                                </template>
                                <span v-else>{{ supplier.city_code ?? '—' }}</span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Kecamatan</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                <template v-if="region.district">
                                    {{ region.district.name }}
                                    <span class="ml-1 font-mono text-xs text-zinc-500"
                                        >({{ region.district.code }})</span
                                    >
                                </template>
                                <span v-else>{{ supplier.district_code ?? '—' }}</span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Kelurahan / Desa</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                <template v-if="region.village">
                                    {{ region.village.name }}
                                    <span class="ml-1 font-mono text-xs text-zinc-500"
                                        >({{ region.village.code }})</span
                                    >
                                </template>
                                <span v-else>{{ supplier.village_code ?? '—' }}</span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Kode Pos</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ supplier.postal_code ?? '—' }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">RT / RW</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-900">
                                {{ supplier.rt ?? '—' }} / {{ supplier.rw ?? '—' }}
                            </dd>
                        </div>
                    </dl>
                </section>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <div
                        class="flex flex-col gap-3 border-b border-zinc-200 pb-3 sm:flex-row sm:items-center sm:justify-between"
                    >
                        <h2 class="text-base font-semibold text-zinc-900">Koordinat &amp; Riwayat</h2>
                        <a
                            v-if="googleMapsUrl"
                            :href="googleMapsUrl"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex w-fit items-center gap-1.5 text-xs font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                        >
                            Buka di Google Maps
                        </a>
                    </div>

                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2 lg:grid-cols-4">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Latitude</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ supplier.latitude ?? '—' }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Longitude</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ supplier.longitude ?? '—' }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Dibuat pada</dt>
                            <dd class="mt-0.5 text-zinc-900">{{ formatTimestamp(supplier.created_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                            <dd class="mt-0.5 text-zinc-900">{{ formatTimestamp(supplier.updated_at) }}</dd>
                        </div>
                    </dl>
                </section>
            </template>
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
                <span class="font-semibold text-zinc-900">{{ supplier.name }}</span>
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
