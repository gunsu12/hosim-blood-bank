<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import {
    formatBloodGroup,
    getBloodUnitStatusMeta,
    getReceiptStatusMeta,
    getSupplySchemeMeta,
    getTransportConditionMeta,
} from '@/lib/bloodStock';
import type { BloodReceipt, ReceiptVerificationMode } from '@/types';

const props = defineProps<{
    receipt: BloodReceipt;
    receipt_verification_mode: ReceiptVerificationMode;
}>();

const { can } = useAuth();
const verifying = ref(false);
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

function formatTimestamp(raw: string | null): string {
    if (!raw) return '—';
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

function verifyReceipt() {
    if (verifying.value) return;
    verifying.value = true;
    router.post(
        `/blood-receipts/${props.receipt.id}/verifications`,
        {},
        {
            onFinish: () => {
                verifying.value = false;
            },
        },
    );
}

function openDeleteDialog() {
    deleteDialogRef.value?.showModal();
}

function confirmDeleteDraft() {
    if (deleting.value) return;
    deleting.value = true;
    router.delete(`/blood-receipts/${props.receipt.id}`, {
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close();
        },
    });
}

let cleanupDialogListeners: (() => void) | undefined;

onMounted(() => {
    const dialog = deleteDialogRef.value;
    if (!dialog) return;

    const onClose = () => {
        dialog.returnValue = '';
    };
    dialog.addEventListener('close', onClose);
    cleanupDialogListeners = () => {
        dialog.removeEventListener('close', onClose);
    };
});

onUnmounted(() => {
    cleanupDialogListeners?.();
});
</script>

<template>
    <Head :title="`Penerimaan ${receipt.receipt_number}`" />

    <AppLayout :title="receipt.receipt_number" :subtitle="receipt.supplier?.name ?? 'Detail Penerimaan Darah'">
        <div class="mx-auto max-w-6xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link href="/blood-receipts" class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900">
                    &larr; Kembali ke Daftar Penerimaan
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="receipt.status !== 'rejected' && can('blood_units.create')"
                        :href="`/blood-units/create?blood_receipt_id=${receipt.id}`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700"
                    >
                        + Tambah Kantong ke Penerimaan Ini
                    </Link>
                    <Link
                        v-if="receipt.status === 'draft' && can('blood_receipts.update')"
                        :href="`/blood-receipts/${receipt.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 hover:bg-zinc-100"
                    >
                        Ubah Data
                    </Link>
                    <AppButton
                        v-if="receipt.status === 'draft' && can('blood_receipts.verify')"
                        type="button"
                        variant="info"
                        :loading="verifying"
                        @click="verifyReceipt"
                    >
                        {{ verifying ? 'Memverifikasi...' : 'Verifikasi & Rilis Stok' }}
                    </AppButton>
                    <AppButton
                        v-if="
                            receipt.status === 'draft' &&
                            (receipt.blood_units?.length ?? 0) === 0 &&
                            can('blood_receipts.update')
                        "
                        type="button"
                        variant="secondary"
                        :loading="deleting"
                        @click="openDeleteDialog"
                    >
                        Hapus Draft
                    </AppButton>
                </div>
            </div>

            <div
                v-if="receipt.status === 'draft'"
                role="status"
                class="rounded-2xl border border-amber-300 bg-amber-50 p-4 text-sm text-amber-950"
            >
                <p class="font-semibold">
                    Menunggu Verifikasi (Mode SOP:
                    {{ receipt_verification_mode === 'direct_available' ? '1 Tahap' : '2 Tahap' }})
                </p>
                <p class="mt-1 text-xs">
                    Kantong yang ditambahkan ke dokumen Draft ini berstatus <strong>Karantina</strong> sampai
                    verifikator menekan tombol <strong>Verifikasi &amp; Rilis Stok</strong>.
                </p>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                    Informasi Dokumen Penerimaan
                </h2>
                <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2 lg:grid-cols-4">
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Nomor Penerimaan</dt>
                        <dd class="mt-0.5 font-mono font-semibold text-zinc-900">{{ receipt.receipt_number }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Surat Jalan UTD</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ receipt.delivery_note_number ?? '—' }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Asal Darah</dt>
                        <dd class="mt-0.5 font-medium text-zinc-900">{{ receipt.supplier?.name ?? '—' }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Status</dt>
                        <dd class="mt-1">
                            <span
                                class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                :class="getReceiptStatusMeta(receipt.status).badgeClass"
                            >
                                {{ getReceiptStatusMeta(receipt.status).label }}
                            </span>
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Skema Pasokan</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ getSupplySchemeMeta(receipt.supply_scheme).label }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Waktu Diterima</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ formatTimestamp(receipt.received_at) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Suhu &amp; Kondisi Datang</dt>
                        <dd class="mt-1">
                            <span
                                class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                :class="getTransportConditionMeta(receipt.transport_condition).badgeClass"
                            >
                                {{ receipt.arrival_temp_c !== null ? `${receipt.arrival_temp_c}°C · ` : ''
                                }}{{ getTransportConditionMeta(receipt.transport_condition).label }}
                            </span>
                        </dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Jatuh Tempo Retur ke PMI</dt>
                        <dd class="mt-0.5 font-medium text-zinc-900">{{ formatDate(receipt.return_due_date) }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Petugas Penerima</dt>
                        <dd class="mt-0.5 text-zinc-900">{{ receipt.receiver?.name ?? '—' }}</dd>
                    </div>
                    <div>
                        <dt class="text-xs font-medium text-zinc-500">Diverifikasi Oleh</dt>
                        <dd class="mt-0.5 text-zinc-900">
                            {{
                                receipt.verifier
                                    ? `${receipt.verifier.name} (${formatTimestamp(receipt.verified_at)})`
                                    : '—'
                            }}
                        </dd>
                    </div>
                    <div class="sm:col-span-2">
                        <dt class="text-xs font-medium text-zinc-500">Pengantar UTD &amp; Catatan</dt>
                        <dd class="mt-0.5 text-zinc-900">
                            {{ receipt.delivered_by ? `Pengantar: ${receipt.delivered_by}. ` : ''
                            }}{{ receipt.notes ?? '—' }}
                        </dd>
                    </div>
                </dl>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <div class="mb-4 flex items-center justify-between">
                    <h2 class="text-base font-semibold text-zinc-900">
                        Daftar Kantong Darah ({{ receipt.blood_units?.length ?? 0 }})
                    </h2>
                </div>

                <div
                    v-if="!receipt.blood_units || receipt.blood_units.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-10 text-center text-sm text-zinc-600"
                >
                    Belum ada kantong darah yang dicatat pada dokumen penerimaan ini.
                </div>

                <div v-else class="table-wrapper">
                    <table class="w-full min-w-[44rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th class="px-4 py-2.5">Nomor Kantong</th>
                                <th class="px-4 py-2.5">Komponen &amp; Golongan</th>
                                <th class="px-4 py-2.5">Penyimpanan</th>
                                <th class="px-4 py-2.5">Retur / Kedaluwarsa</th>
                                <th class="px-4 py-2.5">Status</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-200">
                            <tr v-for="unit in receipt.blood_units" :key="unit.id" class="hover:bg-zinc-50/70">
                                <td class="px-4 py-3 font-mono text-xs font-semibold">
                                    <Link :href="`/blood-units/${unit.id}`" class="text-red-700 hover:underline">
                                        {{ unit.bag_number }} ({{ unit.division_code }})
                                    </Link>
                                </td>
                                <td class="px-4 py-3">
                                    <span class="font-semibold text-zinc-900">
                                        {{ unit.blood_component?.code ?? '—' }}
                                    </span>
                                    <span class="ml-2 rounded bg-red-50 px-2 py-0.5 text-xs font-bold text-red-700">
                                        {{ formatBloodGroup(unit.abo_group, unit.rhesus) }}
                                    </span>
                                </td>
                                <td class="px-4 py-3 text-xs text-zinc-700">
                                    {{ unit.storage?.name ?? '—' }}
                                </td>
                                <td class="px-4 py-3 text-xs text-zinc-700">
                                    <p>Retur: {{ formatDate(unit.return_due_date) }}</p>
                                    <p class="text-zinc-500">Exp: {{ formatTimestamp(unit.expires_at) }}</p>
                                </td>
                                <td class="px-4 py-3">
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="getBloodUnitStatusMeta(unit.status).badgeClass"
                                    >
                                        {{ getBloodUnitStatusMeta(unit.status).label }}
                                    </span>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </section>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-receipt-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-receipt-title" class="text-lg font-semibold text-zinc-900">Hapus draft penerimaan?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Draft penerimaan
                <span class="font-mono font-semibold text-zinc-900">{{ receipt.receipt_number }}</span>
                akan dihapus permanen dan tidak dapat dikembalikan.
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
                <AppButton type="button" variant="primary" :loading="deleting" @click="confirmDeleteDraft">
                    {{ deleting ? 'Menghapus...' : 'Ya, Hapus' }}
                </AppButton>
            </form>
        </dialog>
    </AppLayout>
</template>
