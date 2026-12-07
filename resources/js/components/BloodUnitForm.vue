<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, onMounted, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import {
    ABO_OPTIONS,
    ANTICOAGULANT_OPTIONS,
    BAG_TYPE_OPTIONS,
    IMLTD_STATUS_OPTIONS,
    PHYSICAL_CHECK_OPTIONS,
    RHESUS_OPTIONS,
} from '@/lib/bloodStock';
import type {
    AboGroup,
    Anticoagulant,
    BagType,
    BloodReceiptStatus,
    BloodUnit,
    ImltdStatus,
    PhysicalCheckStatus,
    ReceiptVerificationMode,
    Rhesus,
    StorageStatus,
    StorageType,
    SupplyScheme,
} from '@/types';

interface ComponentOption {
    id: string;
    code: string;
    name: string;
    required_storage_type: StorageType;
    default_shelf_life_days: number;
    default_volume_ml: number | null;
    is_returnable: boolean;
}

interface StorageOption {
    id: string;
    code: string | null;
    name: string;
    type: StorageType;
    status: StorageStatus;
    capacity: number | null;
}

interface SupplierOption {
    uuid: string;
    name: string;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
}

interface ReceiptOption {
    id: string;
    receipt_number: string;
    supplier_uuid: string;
    supply_scheme: SupplyScheme;
    retention_days: number | null;
    return_due_date: string | null;
    received_at: string;
    status: BloodReceiptStatus;
}

const props = withDefaults(
    defineProps<{
        unit?: BloodUnit;
        components: ComponentOption[];
        storages: StorageOption[];
        suppliers: SupplierOption[];
        receipts: ReceiptOption[];
        defaultBloodReceiptId?: string | null;
        receiptVerificationMode?: ReceiptVerificationMode;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        unit: undefined,
        defaultBloodReceiptId: null,
        receiptVerificationMode: undefined,
    },
);

function toDatetimeLocalValue(raw?: string | null): string {
    const date = raw ? new Date(raw) : new Date();
    if (Number.isNaN(date.getTime())) return '';
    return date.toISOString().slice(0, 16);
}

function addDaysToDatetimeLocal(base: string, days: number): string {
    if (!base) return '';
    const date = new Date(`${base}:00Z`);
    if (Number.isNaN(date.getTime())) return '';
    date.setUTCDate(date.getUTCDate() + days);
    return date.toISOString().slice(0, 16);
}

const initialReceipt = props.receipts.find(
    (r) => r.id === (props.unit?.blood_receipt_id ?? props.defaultBloodReceiptId ?? ''),
);

const form = useForm<{
    bag_number: string;
    division_code: string;
    tube_number: string;
    isbt_product_code: string;
    supplier_uuid: string;
    blood_receipt_id: string;
    blood_component_id: string;
    storage_id: string;
    shelf_position: string;
    abo_group: AboGroup;
    rhesus: Rhesus;
    volume_ml: string;
    bag_type: BagType;
    anticoagulant: Anticoagulant;
    special_attributes: string;
    collected_at: string;
    expires_at: string;
    received_at: string;
    return_due_date: string;
    imltd_status: ImltdStatus;
    physical_check_status: PhysicalCheckStatus;
    blood_group_confirmed: boolean;
    cold_chain_compromised: boolean;
}>({
    bag_number: props.unit?.bag_number ?? '',
    division_code: props.unit?.division_code ?? '00',
    tube_number: props.unit?.tube_number ?? '',
    isbt_product_code: props.unit?.isbt_product_code ?? '',
    supplier_uuid: props.unit?.supplier_uuid ?? initialReceipt?.supplier_uuid ?? '',
    blood_receipt_id: props.unit?.blood_receipt_id ?? props.defaultBloodReceiptId ?? '',
    blood_component_id: props.unit?.blood_component_id ?? '',
    storage_id: props.unit?.storage_id ?? '',
    shelf_position: props.unit?.shelf_position ?? '',
    abo_group: props.unit?.abo_group ?? 'O',
    rhesus: props.unit?.rhesus ?? 'positive',
    volume_ml: props.unit?.volume_ml !== undefined ? String(props.unit.volume_ml) : '250',
    bag_type: props.unit?.bag_type ?? 'double',
    anticoagulant: props.unit?.anticoagulant ?? 'cpda1',
    special_attributes: props.unit?.special_attributes ?? '',
    collected_at: toDatetimeLocalValue(props.unit?.collected_at),
    expires_at: props.unit ? toDatetimeLocalValue(props.unit.expires_at) : '',
    received_at: props.unit
        ? toDatetimeLocalValue(props.unit.received_at)
        : toDatetimeLocalValue(initialReceipt?.received_at),
    return_due_date: props.unit?.return_due_date ?? initialReceipt?.return_due_date ?? '',
    imltd_status: props.unit?.imltd_status ?? 'non_reactive',
    physical_check_status: props.unit?.physical_check_status ?? 'pass',
    blood_group_confirmed: props.unit?.blood_group_confirmed ?? false,
    cold_chain_compromised: props.unit?.cold_chain_compromised ?? false,
});

const { can } = useAuth();
const storageLockedByPermission = computed(() => props.method === 'put' && !can('blood_units.move'));

const bagNumberInput = ref<HTMLInputElement | null>(null);
const expiresTouched = ref(Boolean(props.unit));
const volumeTouched = ref(Boolean(props.unit));

onMounted(() => {
    bagNumberInput.value?.focus();
});

const selectedComponent = computed(() => props.components.find((c) => c.id === form.blood_component_id) ?? null);

const matchingStorages = computed(() => {
    const active = props.storages.filter((s) => s.status === 'active');
    if (!selectedComponent.value) return active;
    return active.filter((s) => s.type === selectedComponent.value!.required_storage_type);
});

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

watch(
    () => form.blood_receipt_id,
    (receiptId) => {
        if (props.method === 'post' && receiptId) {
            const receipt = props.receipts.find((r) => r.id === receiptId);
            if (receipt) {
                form.supplier_uuid = receipt.supplier_uuid;
                form.received_at = toDatetimeLocalValue(receipt.received_at);
                if (receipt.return_due_date) {
                    form.return_due_date = receipt.return_due_date;
                }
            }
        }
    },
);

watch(
    () => [form.blood_component_id, form.collected_at] as const,
    ([componentId, collectedAt]) => {
        const comp = props.components.find((c) => c.id === componentId);
        if (!comp) return;
        if (props.method === 'post' && !volumeTouched.value && comp.default_volume_ml) {
            form.volume_ml = String(comp.default_volume_ml);
        }
        if (props.method === 'post' && !expiresTouched.value && collectedAt) {
            form.expires_at = addDaysToDatetimeLocal(collectedAt, comp.default_shelf_life_days);
        }
    },
);

function submit() {
    const options = { preserveScroll: true };
    if (props.method === 'put') {
        form.put(props.action, options);
    } else {
        form.post(props.action, options);
    }
}
</script>

<template>
    <form :action="action" method="post" class="space-y-6" @submit.prevent="submit">
        <div
            v-if="errorEntries.length > 0"
            role="alert"
            class="rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
        >
            <p class="font-semibold">Periksa kembali data kantong berikut:</p>
            <ul class="mt-1 list-disc pl-5 text-xs">
                <li v-for="[field, message] in errorEntries" :key="field">{{ message }}</li>
            </ul>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-4">
            <div class="sm:col-span-2">
                <label for="unit-bag-number" class="block text-sm font-medium text-zinc-800">
                    Nomor Kantong / DIN <span class="text-red-600">*</span>
                </label>
                <input
                    id="unit-bag-number"
                    ref="bagNumberInput"
                    v-model="form.bag_number"
                    name="bag_number"
                    type="text"
                    required
                    autofocus
                    autocomplete="off"
                    maxlength="64"
                    placeholder="Contoh: W360126123456"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase placeholder:font-sans placeholder:normal-case placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>

            <div>
                <label for="unit-division" class="block text-sm font-medium text-zinc-800">Kode Pembagian</label>
                <input
                    id="unit-division"
                    v-model="form.division_code"
                    name="division_code"
                    type="text"
                    maxlength="8"
                    placeholder="00"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
                <p class="mt-1 text-xs text-zinc-500">Default `00` (atau `A0`/`B0` untuk aliquot).</p>
            </div>

            <div>
                <label for="unit-tube" class="block text-sm font-medium text-zinc-800">Nomor Selang / Segmen</label>
                <input
                    id="unit-tube"
                    v-model="form.tube_number"
                    name="tube_number"
                    type="text"
                    maxlength="64"
                    placeholder="Opsional"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-3">
            <div>
                <label for="unit-component" class="block text-sm font-medium text-zinc-800">
                    Komponen Darah <span class="text-red-600">*</span>
                </label>
                <select
                    id="unit-component"
                    v-model="form.blood_component_id"
                    name="blood_component_id"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <option value="" disabled>Pilih komponen</option>
                    <option v-for="comp in components" :key="comp.id" :value="comp.id">
                        {{ comp.code }} — {{ comp.name }}
                    </option>
                </select>
            </div>

            <div>
                <label for="unit-abo" class="block text-sm font-medium text-zinc-800">
                    Golongan Darah (ABO) <span class="text-red-600">*</span>
                </label>
                <select
                    id="unit-abo"
                    v-model="form.abo_group"
                    name="abo_group"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <option v-for="opt in ABO_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
                </select>
            </div>

            <div>
                <label for="unit-rhesus" class="block text-sm font-medium text-zinc-800">
                    Rhesus <span class="text-red-600">*</span>
                </label>
                <select
                    id="unit-rhesus"
                    v-model="form.rhesus"
                    name="rhesus"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <option v-for="opt in RHESUS_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
                </select>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-4">
            <div>
                <label for="unit-volume" class="block text-sm font-medium text-zinc-800">
                    Volume (mL) <span class="text-red-600">*</span>
                </label>
                <input
                    id="unit-volume"
                    v-model="form.volume_ml"
                    name="volume_ml"
                    type="number"
                    min="10"
                    max="1000"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                    @input="volumeTouched = true"
                />
            </div>

            <div>
                <label for="unit-bag-type" class="block text-sm font-medium text-zinc-800">Tipe Kantong</label>
                <select
                    id="unit-bag-type"
                    v-model="form.bag_type"
                    name="bag_type"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option v-for="opt in BAG_TYPE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
                </select>
            </div>

            <div>
                <label for="unit-anticoagulant" class="block text-sm font-medium text-zinc-800">Antikoagulan</label>
                <select
                    id="unit-anticoagulant"
                    v-model="form.anticoagulant"
                    name="anticoagulant"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option v-for="opt in ANTICOAGULANT_OPTIONS" :key="opt.value" :value="opt.value">
                        {{ opt.label }}
                    </option>
                </select>
            </div>

            <div>
                <label for="unit-isbt" class="block text-sm font-medium text-zinc-800">Kode Produk ISBT</label>
                <input
                    id="unit-isbt"
                    v-model="form.isbt_product_code"
                    name="isbt_product_code"
                    type="text"
                    maxlength="16"
                    placeholder="Opsional"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase"
                />
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 rounded-xl border border-zinc-200 bg-zinc-50/70 p-4 sm:grid-cols-2">
            <div>
                <label for="unit-receipt" class="block text-sm font-medium text-zinc-800">Dokumen Penerimaan</label>
                <select
                    id="unit-receipt"
                    v-model="form.blood_receipt_id"
                    name="blood_receipt_id"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option value="">Input Mandiri (Tanpa Dokumen Dropping)</option>
                    <option v-for="r in receipts" :key="r.id" :value="r.id">{{ r.receipt_number }}</option>
                </select>
            </div>

            <div>
                <label for="unit-supplier" class="block text-sm font-medium text-zinc-800">
                    Asal Darah (UTD) <span class="text-red-600">*</span>
                </label>
                <select
                    id="unit-supplier"
                    v-model="form.supplier_uuid"
                    name="supplier_uuid"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option value="" disabled>Pilih UTD PMI</option>
                    <option v-for="s in suppliers" :key="s.uuid" :value="s.uuid">{{ s.name }}</option>
                </select>
            </div>

            <div>
                <label for="unit-storage" class="block text-sm font-medium text-zinc-800">
                    Unit Penyimpanan <span class="text-red-600">*</span>
                </label>
                <select
                    id="unit-storage"
                    v-model="form.storage_id"
                    name="storage_id"
                    required
                    :disabled="storageLockedByPermission"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 disabled:cursor-not-allowed disabled:bg-zinc-100 disabled:text-zinc-500"
                >
                    <option value="" disabled>Pilih chiller / freezer / agitator</option>
                    <option v-for="s in matchingStorages" :key="s.id" :value="s.id">
                        {{ s.name }}{{ s.code ? ` (${s.code})` : '' }}
                    </option>
                </select>
                <p v-if="storageLockedByPermission" class="mt-1 text-xs text-zinc-500">
                    Pemindahan unit penyimpanan memerlukan izin <code class="font-mono">blood_units.move</code> atau
                    gunakan menu Pindah Penyimpanan di halaman detail.
                </p>
                <p v-else-if="selectedComponent && matchingStorages.length === 0" class="mt-1 text-xs text-amber-700">
                    Belum ada unit penyimpanan aktif yang bertipe sesuai untuk komponen {{ selectedComponent.code }}.
                </p>
            </div>

            <div>
                <label for="unit-shelf" class="block text-sm font-medium text-zinc-800">Posisi Rak / Laci</label>
                <input
                    id="unit-shelf"
                    v-model="form.shelf_position"
                    name="shelf_position"
                    type="text"
                    maxlength="50"
                    placeholder="Contoh: Rak 2 - A1"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                />
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-4">
            <div>
                <label for="unit-collected" class="block text-sm font-medium text-zinc-800">
                    Waktu Aftap (Donor) <span class="text-red-600">*</span>
                </label>
                <input
                    id="unit-collected"
                    v-model="form.collected_at"
                    name="collected_at"
                    type="datetime-local"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2.5 text-sm text-zinc-900"
                />
            </div>

            <div>
                <label for="unit-received" class="block text-sm font-medium text-zinc-800">Waktu Diterima</label>
                <input
                    id="unit-received"
                    v-model="form.received_at"
                    name="received_at"
                    type="datetime-local"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2.5 text-sm text-zinc-900"
                />
            </div>

            <div>
                <label for="unit-expires" class="block text-sm font-medium text-zinc-800">
                    Waktu Kedaluwarsa <span class="text-red-600">*</span>
                </label>
                <input
                    id="unit-expires"
                    v-model="form.expires_at"
                    name="expires_at"
                    type="datetime-local"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2.5 text-sm text-zinc-900"
                    @input="expiresTouched = true"
                />
            </div>

            <div>
                <label for="unit-return-due" class="block text-sm font-medium text-zinc-800">
                    Tanggal Retur ke PMI
                </label>
                <input
                    id="unit-return-due"
                    v-model="form.return_due_date"
                    name="return_due_date"
                    type="date"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3 py-2.5 text-sm text-zinc-900"
                />
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
            <div>
                <label for="unit-imltd" class="block text-sm font-medium text-zinc-800">Status Uji Saring IMLTD</label>
                <select
                    id="unit-imltd"
                    v-model="form.imltd_status"
                    name="imltd_status"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option v-for="opt in IMLTD_STATUS_OPTIONS" :key="opt.value" :value="opt.value">
                        {{ opt.label }}
                    </option>
                </select>
            </div>

            <div>
                <label for="unit-physical" class="block text-sm font-medium text-zinc-800"
                    >Pemeriksaan Fisik Kantong</label
                >
                <select
                    id="unit-physical"
                    v-model="form.physical_check_status"
                    name="physical_check_status"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900"
                >
                    <option v-for="opt in PHYSICAL_CHECK_OPTIONS" :key="opt.value" :value="opt.value">
                        {{ opt.label }}
                    </option>
                </select>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <label class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-white p-4">
                <input
                    v-model="form.blood_group_confirmed"
                    name="blood_group_confirmed"
                    type="checkbox"
                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                />
                <span>
                    <span class="block text-sm font-medium text-zinc-900">Golongan Darah Dikonfirmasi BDRS</span>
                    <span class="mt-0.5 block text-xs text-zinc-600">
                        Centang jika telah dilakukan konfirmasi ulang (re-typing) golongan darah di BDRS.
                    </span>
                </span>
            </label>

            <label class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-white p-4">
                <input
                    v-model="form.cold_chain_compromised"
                    name="cold_chain_compromised"
                    type="checkbox"
                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                />
                <span>
                    <span class="block text-sm font-medium text-zinc-900">Rantai Dingin Terganggu</span>
                    <span class="mt-0.5 block text-xs text-zinc-600">
                        Centang jika kantong pernah mengalami penyimpangan suhu (otomatis dikarantina).
                    </span>
                </span>
            </label>
        </div>

        <div class="flex flex-col-reverse gap-3 border-t border-zinc-200 pt-6 sm:flex-row sm:justify-end">
            <Link
                :href="cancelHref"
                class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 hover:bg-zinc-100"
            >
                Batal
            </Link>
            <AppButton type="submit" variant="primary" :loading="form.processing">
                {{ form.processing ? 'Menyimpan...' : submitLabel }}
            </AppButton>
        </div>
    </form>
</template>
