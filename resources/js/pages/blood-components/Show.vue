<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import { getStorageTypeMeta } from '@/lib/storageTypes';
import type { BloodComponent } from '@/types';

const props = defineProps<{
    component: BloodComponent;
}>();

const { can } = useAuth();
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const storageMeta = computed(() => getStorageTypeMeta(props.component.required_storage_type));

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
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
    router.delete(`/blood-components/${props.component.id}`, {
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close('deleted');
        },
    });
}

let cleanupDialog: (() => void) | undefined;
onMounted(() => {
    const dialog = deleteDialogRef.value;
    if (!dialog) return;
    const onClose = () => {
        dialog.returnValue = '';
    };
    dialog.addEventListener('close', onClose);
    cleanupDialog = () => dialog.removeEventListener('close', onClose);
});
onUnmounted(() => cleanupDialog?.());
</script>

<template>
    <Head :title="`${component.code} — ${component.name}`" />

    <AppLayout :title="component.name" :subtitle="`Kode Komponen: ${component.code}`">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/blood-components"
                    class="inline-flex w-fit items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900"
                >
                    &larr; Kembali ke Daftar Komponen Darah
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="can('blood_components.update')"
                        :href="`/blood-components/${component.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100"
                    >
                        Ubah Data
                    </Link>
                    <AppButton
                        v-if="can('blood_components.delete')"
                        type="button"
                        variant="primary"
                        @click="openDeleteDialog"
                    >
                        Hapus Data
                    </AppButton>
                </div>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                    Spesifikasi Komponen Darah
                </h2>
                <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2 lg:grid-cols-3">
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Kode Komponen</dt>
                        <dd class="mt-0.5 font-mono font-semibold text-red-700">{{ component.code }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Nama Komponen</dt>
                        <dd class="mt-0.5 font-medium text-zinc-900">{{ component.name }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Kode ISBT 128</dt>
                        <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ component.isbt_code ?? '—' }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Tipe Penyimpanan Wajib</dt>
                        <dd class="mt-1">
                            <span
                                class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                :class="storageMeta.badgeClass"
                            >
                                {{ storageMeta.label }}
                            </span>
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Rentang Suhu Aman</dt>
                        <dd class="mt-0.5 font-mono text-xs text-zinc-900">
                            {{ component.min_temp_c }}°C s.d. {{ component.max_temp_c }}°C
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Masa Simpan Default</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ component.default_shelf_life_days }} hari</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Volume Standar</dt>
                        <dd class="mt-0.5 text-zinc-900">
                            {{ component.default_volume_ml ? `${component.default_volume_ml} mL` : '—' }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Ambang Stok Kritis</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ component.min_stock_threshold }} kantong</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Rotasi Retur ke PMI</dt>
                        <dd class="mt-0.5 text-zinc-900">
                            {{ component.is_returnable ? 'Ya, dapat diretur' : 'Tidak ikut retur' }}
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Status</dt>
                        <dd class="mt-1">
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
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Dibuat pada</dt>
                        <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(component.created_at) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                        <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(component.updated_at) }}</dd>
                    </div>
                    <div class="sm:col-span-2 lg:col-span-3">
                        <dt class="text-xs font-medium text-zinc-500">Deskripsi</dt>
                        <dd class="mt-0.5 whitespace-pre-line text-zinc-900">
                            {{ component.description ?? '—' }}
                        </dd>
                    </div>
                </dl>
            </section>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-component-dialog-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-component-dialog-title" class="text-lg font-semibold text-zinc-900">
                Hapus komponen darah?
            </h1>
            <p class="mt-2 text-sm text-zinc-600">
                Komponen <span class="font-semibold text-zinc-900">{{ component.name }}</span> akan dihapus secara
                permanen.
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
