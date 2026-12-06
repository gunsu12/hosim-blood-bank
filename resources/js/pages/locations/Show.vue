<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getStorageTypeMeta } from '@/lib/storageTypes';
import type { Location } from '@/types';

const props = defineProps<{
    location: Location;
}>();

const { can } = useAuth();

const deleting = ref(false);
const isLoadingPage = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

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
    router.delete(`/locations/${props.location.id}`, {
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
        if (visit.method === 'get' && visit.url.pathname.startsWith('/locations')) {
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
    <Head :title="location.name" />

    <AppLayout :title="location.name" subtitle="Detail lokasi dan daftar unit penyimpanan terdaftar">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/locations"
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
                    Kembali ke Daftar Lokasi
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="can('storages.create')"
                        :href="`/storages/create?location_id=${location.id}`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-sky-200 bg-sky-50 px-4 py-2 text-sm font-medium text-sky-800 transition hover:bg-sky-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-700"
                    >
                        Tambah Penyimpanan
                    </Link>
                    <Link
                        v-if="can('locations.update')"
                        :href="`/locations/${location.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                    >
                        Ubah Lokasi
                    </Link>
                    <AppButton v-if="can('locations.delete')" type="button" variant="primary" @click="openDeleteDialog">
                        Hapus Lokasi
                    </AppButton>
                </div>
            </div>

            <div v-if="isLoadingPage" role="status" class="space-y-6">
                <span class="sr-only">Memuat halaman detail lokasi...</span>
                <section aria-hidden="true" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <AppSkeleton class="h-5 w-44" />
                    <div class="mt-6 space-y-4">
                        <AppSkeleton class="h-4 w-2/3" />
                        <AppSkeleton class="h-4 w-full" />
                        <AppSkeleton class="h-4 w-1/3" />
                    </div>
                </section>
            </div>

            <template v-else>
                <section v-if="can('storages.view')" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Informasi Lokasi
                    </h2>
                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">UUID Lokasi</dt>
                            <dd class="mt-0.5 break-all font-mono text-xs text-zinc-800">{{ location.id }}</dd>
                        </div>
                        <div v-if="can('storages.view')">
                            <dt class="text-xs font-medium text-zinc-500">Jumlah Unit Penyimpanan</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">
                                {{ location.storages?.length ?? 0 }} unit terdaftar
                            </dd>
                        </div>
                        <div class="sm:col-span-2">
                            <dt class="text-xs font-medium text-zinc-500">Nama Lokasi</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">{{ location.name }}</dd>
                        </div>
                        <div class="sm:col-span-2">
                            <dt class="text-xs font-medium text-zinc-500">Deskripsi</dt>
                            <dd class="mt-0.5 whitespace-pre-line text-zinc-900">
                                {{ location.description ?? '—' }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Dibuat pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(location.created_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(location.updated_at) }}</dd>
                        </div>
                    </dl>
                </section>

                <section v-if="can('storages.view')" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <div
                        class="flex flex-col gap-2 border-b border-zinc-200 pb-3 sm:flex-row sm:items-center sm:justify-between"
                    >
                        <h2 id="location-storages-heading" class="text-base font-semibold text-zinc-900">
                            Unit Penyimpanan di Lokasi Ini
                        </h2>
                        <Link
                            :href="`/storages?location_id=${location.id}`"
                            class="text-xs font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                        >
                            Lihat di Daftar Penyimpanan
                        </Link>
                    </div>

                    <div
                        v-if="!location.storages || location.storages.length === 0"
                        class="mt-4 rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-8 text-center"
                    >
                        <p class="text-sm font-medium text-zinc-800">Belum ada unit penyimpanan di lokasi ini.</p>
                        <div v-if="can('storages.create')" class="mt-4">
                            <Link
                                :href="`/storages/create?location_id=${location.id}`"
                                class="inline-flex min-h-11 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                            >
                                Tambah Unit Penyimpanan
                            </Link>
                        </div>
                    </div>

                    <ul v-else aria-labelledby="location-storages-heading" class="mt-4 divide-y divide-zinc-200">
                        <li
                            v-for="storage in location.storages"
                            :key="storage.id"
                            class="flex flex-col gap-3 py-3.5 sm:flex-row sm:items-center sm:justify-between"
                        >
                            <div class="min-w-0 space-y-1">
                                <div class="flex flex-wrap items-center gap-2">
                                    <Link
                                        :href="`/storages/${storage.id}`"
                                        class="text-sm font-semibold text-zinc-900 underline-offset-4 hover:text-red-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                    >
                                        {{ storage.name }}
                                    </Link>
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getStorageTypeMeta(storage.type).badgeClass"
                                    >
                                        {{ getStorageTypeMeta(storage.type).label }}
                                    </span>
                                </div>
                                <p v-if="storage.description" class="text-xs text-zinc-600">
                                    {{ storage.description }}
                                </p>
                            </div>
                            <Link
                                :href="`/storages/${storage.id}`"
                                class="inline-flex min-h-9 w-fit shrink-0 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                            >
                                Lihat Unit
                            </Link>
                        </li>
                    </ul>
                </section>
            </template>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-location-dialog-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-location-dialog-title" class="text-lg font-semibold text-zinc-900">Hapus data lokasi?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Lokasi
                <span class="font-semibold text-zinc-900">{{ location.name }}</span>
                akan dihapus secara permanen. Lokasi yang masih memiliki unit penyimpanan tidak dapat dihapus.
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
