<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getStorageStatusMeta, getStorageTypeMeta } from '@/lib/storageTypes';
import type { Storage } from '@/types';

const props = defineProps<{
    storage: Storage;
}>();

const { can } = useAuth();

const deleting = ref(false);
const isLoadingPage = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const typeMeta = computed(() => getStorageTypeMeta(props.storage.type));
const statusMeta = computed(() => getStorageStatusMeta(props.storage.status));

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    const date = new Date(`${raw}T00:00:00`);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleDateString('id-ID', { dateStyle: 'medium' });
}

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', {
        dateStyle: 'medium',
        timeStyle: 'short',
    });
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
    router.delete(`/storages/${props.storage.id}`, {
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
        if (visit.method === 'get' && visit.url.pathname.startsWith('/storages')) {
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
    <Head :title="storage.name" />

    <AppLayout :title="storage.name" :subtitle="typeMeta.label">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/storages"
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
                    Kembali ke Daftar Penyimpanan
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="can('storages.update')"
                        :href="`/storages/${storage.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                    >
                        Ubah Data
                    </Link>
                    <AppButton v-if="can('storages.delete')" type="button" variant="primary" @click="openDeleteDialog">
                        Hapus Data
                    </AppButton>
                </div>
            </div>

            <div v-if="isLoadingPage" role="status" class="space-y-6">
                <span class="sr-only">Memuat halaman detail penyimpanan...</span>
                <section aria-hidden="true" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <AppSkeleton class="h-5 w-44" />
                    <div class="mt-6 space-y-4">
                        <AppSkeleton class="h-4 w-2/3" />
                        <AppSkeleton class="h-4 w-1/2" />
                        <AppSkeleton class="h-4 w-full" />
                    </div>
                </section>
            </div>

            <section v-else class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                    Informasi Unit Penyimpanan
                </h2>
                <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2">
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">UUID Penyimpanan</dt>
                        <dd class="mt-0.5 break-all font-mono text-xs text-zinc-800">{{ storage.id }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Tipe Penyimpanan</dt>
                        <dd class="mt-1 space-y-1">
                            <span
                                class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                :class="typeMeta.badgeClass"
                            >
                                {{ typeMeta.label }}
                            </span>
                            <p class="text-xs text-zinc-500">{{ typeMeta.hint }}</p>
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Kode Aset Alat</dt>
                        <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ storage.code ?? '—' }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Status Operasional</dt>
                        <dd class="mt-1">
                            <span
                                class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium"
                                :class="statusMeta.badgeClass"
                            >
                                <span class="size-1.5 rounded-full" :class="statusMeta.dotClass" aria-hidden="true" />
                                {{ statusMeta.label }}
                            </span>
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Kapasitas Maksimal</dt>
                        <dd class="mt-0.5 text-zinc-900">
                            {{ storage.capacity ? `${storage.capacity} kantong` : '—' }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Rentang Suhu Target</dt>
                        <dd class="mt-0.5 font-mono text-xs text-zinc-900">
                            {{
                                storage.min_temp_c !== null && storage.max_temp_c !== null
                                    ? `${storage.min_temp_c}°C s.d. ${storage.max_temp_c}°C`
                                    : '—'
                            }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Kalibrasi Terakhir</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ formatDate(storage.last_calibrated_at) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Jadwal Kalibrasi Berikutnya</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ formatDate(storage.next_calibration_at) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Nama Unit</dt>
                        <dd class="mt-0.5 font-medium text-zinc-900">{{ storage.name }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Lokasi Penempatan</dt>
                        <dd class="mt-0.5">
                            <Link
                                v-if="storage.location && can('locations.view')"
                                :href="`/locations/${storage.location.id}`"
                                class="font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                            >
                                {{ storage.location.name }}
                            </Link>
                            <span v-else-if="storage.location" class="font-medium text-zinc-900">{{
                                storage.location.name
                            }}</span>
                            <span v-else class="break-all font-mono text-xs text-zinc-700">{{
                                storage.location_id
                            }}</span>
                            <p v-if="storage.location?.description" class="mt-1 text-xs text-zinc-500">
                                {{ storage.location.description }}
                            </p>
                        </dd>
                    </div>
                    <div class="sm:col-span-2">
                        <dt class="text-xs font-medium text-zinc-500">Deskripsi</dt>
                        <dd class="mt-0.5 whitespace-pre-line text-zinc-900">
                            {{ storage.description ?? '—' }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Dibuat pada</dt>
                        <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(storage.created_at) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                        <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(storage.updated_at) }}</dd>
                    </div>
                </dl>
            </section>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-storage-dialog-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-storage-dialog-title" class="text-lg font-semibold text-zinc-900">
                Hapus unit penyimpanan?
            </h1>
            <p class="mt-2 text-sm text-zinc-600">
                Unit
                <span class="font-semibold text-zinc-900">{{ storage.name }}</span>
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
