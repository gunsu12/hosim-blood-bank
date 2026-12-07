<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import {
    formatBloodGroup,
    getAnticoagulantLabel,
    getBagTypeLabel,
    getBloodUnitStatusMeta,
    getImltdLabel,
    getPhysicalCheckLabel,
    MOVEMENT_ACTION_LABELS,
} from '@/lib/bloodStock';
import type { BloodUnit, BloodUnitStatus, StorageStatus, StorageType } from '@/types';

interface StorageOption {
    id: string;
    code: string | null;
    name: string;
    type: StorageType;
    status: StorageStatus;
    capacity: number | null;
}

const props = defineProps<{
    unit: BloodUnit;
    storages: StorageOption[];
    allowed_transitions: BloodUnitStatus[];
    release_eligible: boolean;
}>();

const { can } = useAuth();
const statusMeta = computed(() => getBloodUnitStatusMeta(props.unit.status));
const isTerminal = computed(() => ['discarded', 'transfused', 'returned_to_supplier'].includes(props.unit.status));
const isInStorage = computed(() =>
    ['quarantined', 'available', 'reserved', 'return_scheduled', 'expired'].includes(props.unit.status),
);

const moveForm = useForm({
    storage_id: props.unit.storage_id ?? '',
    shelf_position: props.unit.shelf_position ?? '',
    reason: '',
});

const statusForm = useForm<{
    status: BloodUnitStatus | '';
    reason: string;
}>({
    status: props.allowed_transitions[0] ?? '',
    reason: '',
});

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

function submitMove() {
    moveForm.post(`/blood-units/${props.unit.id}/moves`, { preserveScroll: true });
}

function submitStatus() {
    if (!statusForm.status) return;
    statusForm.post(`/blood-units/${props.unit.id}/statuses`, { preserveScroll: true });
}
</script>

<template>
    <Head :title="`Kantong ${unit.bag_number}`" />

    <AppLayout
        :title="`${unit.bag_number} (${unit.division_code})`"
        :subtitle="`${unit.blood_component?.name ?? ''} · Golongan ${formatBloodGroup(unit.abo_group, unit.rhesus)}`"
    >
        <div class="mx-auto max-w-6xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link href="/blood-units" class="inline-flex text-sm font-medium text-zinc-600 hover:text-zinc-900">
                    &larr; Kembali ke Daftar Stok Darah
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="unit.blood_receipt && can('blood_receipts.view')"
                        :href="`/blood-receipts/${unit.blood_receipt.id}`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 hover:bg-zinc-100"
                    >
                        Lihat Penerimaan ({{ unit.blood_receipt.receipt_number }})
                    </Link>
                    <Link
                        v-if="!isTerminal && can('blood_units.update')"
                        :href="`/blood-units/${unit.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 hover:bg-zinc-100"
                    >
                        Ubah Data
                    </Link>
                </div>
            </div>

            <div class="grid grid-cols-1 gap-6 lg:grid-cols-3">
                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs lg:col-span-2">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Identitas &amp; Spesifikasi Kantong
                    </h2>
                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-3">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Nomor Kantong</dt>
                            <dd class="mt-0.5 font-mono font-semibold text-zinc-900">
                                {{ unit.bag_number }} ({{ unit.division_code }})
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Golongan &amp; Komponen</dt>
                            <dd class="mt-0.5 font-semibold text-red-700">
                                {{ formatBloodGroup(unit.abo_group, unit.rhesus) }} ·
                                {{ unit.blood_component?.code ?? '—' }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Status</dt>
                            <dd class="mt-1">
                                <span
                                    class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                    :class="statusMeta.badgeClass"
                                >
                                    {{ statusMeta.label }}
                                </span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Asal Darah (UTD)</dt>
                            <dd class="mt-0.5 text-zinc-900">{{ unit.supplier?.name ?? '—' }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Lokasi Simpan</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                {{ unit.storage?.name ?? 'Di luar penyimpanan' }}
                                <span v-if="unit.shelf_position" class="block text-xs text-zinc-500">
                                    {{ unit.shelf_position }}
                                </span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Volume / Kantong / Pengawet</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                {{ unit.volume_ml }} mL · {{ getBagTypeLabel(unit.bag_type) }} ·
                                {{ getAnticoagulantLabel(unit.anticoagulant) }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Waktu Aftap</dt>
                            <dd class="mt-0.5 text-zinc-900">{{ formatTimestamp(unit.collected_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Jatuh Tempo Retur PMI</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">{{ formatDate(unit.return_due_date) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Kedaluwarsa</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">{{ formatTimestamp(unit.expires_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Uji Saring IMLTD</dt>
                            <dd class="mt-0.5 text-zinc-900">{{ getImltdLabel(unit.imltd_status) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Pemeriksaan Fisik</dt>
                            <dd class="mt-0.5 text-zinc-900">
                                {{ getPhysicalCheckLabel(unit.physical_check_status) }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Catatan Status</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ unit.status_reason ?? '—' }}</dd>
                        </div>
                    </dl>
                </section>

                <div class="space-y-6">
                    <section
                        v-if="isInStorage && can('blood_units.move')"
                        class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs"
                    >
                        <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                            Pindah Penyimpanan
                        </h2>
                        <form class="mt-4 space-y-3" @submit.prevent="submitMove">
                            <p v-if="moveForm.errors.storage_id" class="text-xs font-medium text-red-600">
                                {{ moveForm.errors.storage_id }}
                            </p>
                            <div>
                                <label for="move-storage" class="block text-xs font-medium text-zinc-700">
                                    Unit Tujuan
                                </label>
                                <select
                                    id="move-storage"
                                    v-model="moveForm.storage_id"
                                    required
                                    class="mt-1 block min-h-10 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option v-for="s in storages" :key="s.id" :value="s.id">{{ s.name }}</option>
                                </select>
                            </div>
                            <div>
                                <label for="move-shelf" class="block text-xs font-medium text-zinc-700">
                                    Rak / Laci Baru
                                </label>
                                <input
                                    id="move-shelf"
                                    v-model="moveForm.shelf_position"
                                    type="text"
                                    maxlength="50"
                                    class="mt-1 block min-h-10 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                />
                            </div>
                            <div>
                                <label for="move-reason" class="block text-xs font-medium text-zinc-700">Alasan</label>
                                <input
                                    id="move-reason"
                                    v-model="moveForm.reason"
                                    type="text"
                                    maxlength="500"
                                    placeholder="Opsional"
                                    class="mt-1 block min-h-10 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                />
                            </div>
                            <AppButton type="submit" variant="secondary" :loading="moveForm.processing">
                                Pindahkan Kantong
                            </AppButton>
                        </form>
                    </section>

                    <section
                        v-if="
                            allowed_transitions.length > 0 &&
                            (can('blood_units.update') || can('blood_units.quarantine') || can('blood_units.discard'))
                        "
                        class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs"
                    >
                        <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                            Ubah Status Kantong
                        </h2>
                        <form class="mt-4 space-y-3" @submit.prevent="submitStatus">
                            <p v-if="statusForm.errors.status" class="text-xs font-medium text-red-600">
                                {{ statusForm.errors.status }}
                            </p>
                            <p v-if="statusForm.errors.reason" class="text-xs font-medium text-red-600">
                                {{ statusForm.errors.reason }}
                            </p>
                            <div>
                                <label for="status-target" class="block text-xs font-medium text-zinc-700">
                                    Status Baru
                                </label>
                                <select
                                    id="status-target"
                                    v-model="statusForm.status"
                                    required
                                    class="mt-1 block min-h-10 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                >
                                    <option v-for="st in allowed_transitions" :key="st" :value="st">
                                        {{ getBloodUnitStatusMeta(st).label }}
                                    </option>
                                </select>
                            </div>
                            <div>
                                <label for="status-reason" class="block text-xs font-medium text-zinc-700">
                                    Alasan / Keterangan
                                </label>
                                <input
                                    id="status-reason"
                                    v-model="statusForm.reason"
                                    type="text"
                                    maxlength="500"
                                    placeholder="Wajib diisi untuk Karantina / Dimusnahkan"
                                    class="mt-1 block min-h-10 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900"
                                />
                            </div>
                            <p v-if="!release_eligible && unit.status === 'quarantined'" class="text-xs text-amber-700">
                                Kantong ini belum memenuhi syarat rilis ke Available (cek IMLTD, fisik, cold chain, dan
                                kedaluwarsa).
                            </p>
                            <AppButton type="submit" variant="primary" :loading="statusForm.processing">
                                Simpan Status
                            </AppButton>
                        </form>
                    </section>
                </div>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                    Riwayat Mutasi &amp; Jejak Audit ({{ unit.movements?.length ?? 0 }})
                </h2>

                <div
                    v-if="!unit.movements || unit.movements.length === 0"
                    class="py-8 text-center text-sm text-zinc-500"
                >
                    Belum ada riwayat mutasi.
                </div>

                <div v-else class="table-wrapper mt-4">
                    <table class="w-full min-w-[44rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th class="px-4 py-2.5">Waktu</th>
                                <th class="px-4 py-2.5">Aksi</th>
                                <th class="px-4 py-2.5">Perubahan Lokasi</th>
                                <th class="px-4 py-2.5">Status</th>
                                <th class="px-4 py-2.5">Petugas &amp; Alasan</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-200">
                            <tr v-for="m in unit.movements" :key="m.id">
                                <td class="px-4 py-3 text-xs text-zinc-700">{{ formatTimestamp(m.occurred_at) }}</td>
                                <td class="px-4 py-3 font-medium text-zinc-900">
                                    {{ MOVEMENT_ACTION_LABELS[m.action_type] }}
                                </td>
                                <td class="px-4 py-3 text-xs text-zinc-700">
                                    {{ m.from_storage?.name ?? '—' }} &rarr; {{ m.to_storage?.name ?? '—' }}
                                </td>
                                <td class="px-4 py-3 text-xs">
                                    {{ m.from_status ? getBloodUnitStatusMeta(m.from_status).label : '—' }} &rarr;
                                    <span class="font-semibold">{{ getBloodUnitStatusMeta(m.to_status).label }}</span>
                                </td>
                                <td class="px-4 py-3 text-xs text-zinc-700">
                                    <p class="font-medium text-zinc-900">{{ m.actor?.name ?? '—' }}</p>
                                    <p v-if="m.reason" class="text-zinc-600">{{ m.reason }}</p>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    </AppLayout>
</template>
