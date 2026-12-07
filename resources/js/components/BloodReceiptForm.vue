<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { SUPPLY_SCHEME_OPTIONS, TRANSPORT_CONDITION_OPTIONS } from '@/lib/bloodStock';
import type { BloodReceipt, ReceiptVerificationMode, SupplyScheme, TransportCondition } from '@/types';

interface SupplierOption {
    uuid: string;
    name: string;
    facility_code: string | null;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
}

const props = withDefaults(
    defineProps<{
        receipt?: BloodReceipt;
        suppliers: SupplierOption[];
        receiptVerificationMode?: ReceiptVerificationMode;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        receipt: undefined,
        receiptVerificationMode: undefined,
    },
);

function toDatetimeLocalValue(raw?: string): string {
    const date = raw ? new Date(raw) : new Date();
    if (Number.isNaN(date.getTime())) return '';
    return date.toISOString().slice(0, 16);
}

function addDaysToDateInput(dateTimeLocal: string, days: number): string {
    const datePart = dateTimeLocal.slice(0, 10);
    if (!/^\d{4}-\d{2}-\d{2}$/.test(datePart)) return '';
    const dt = new Date(`${datePart}T00:00:00Z`);
    dt.setUTCDate(dt.getUTCDate() + days);
    return dt.toISOString().slice(0, 10);
}

const form = useForm<{
    supplier_uuid: string;
    delivery_note_number: string;
    supply_scheme: SupplyScheme;
    retention_days: string;
    return_due_date: string;
    received_at: string;
    arrival_temp_c: string;
    transport_condition: TransportCondition;
    delivered_by: string;
    notes: string;
}>({
    supplier_uuid: props.receipt?.supplier_uuid ?? '',
    delivery_note_number: props.receipt?.delivery_note_number ?? '',
    supply_scheme: props.receipt?.supply_scheme ?? 'dropping',
    retention_days:
        props.receipt?.retention_days !== null && props.receipt?.retention_days !== undefined
            ? String(props.receipt.retention_days)
            : '',
    return_due_date: props.receipt?.return_due_date ?? '',
    received_at: toDatetimeLocalValue(props.receipt?.received_at),
    arrival_temp_c: props.receipt?.arrival_temp_c ?? '',
    transport_condition: props.receipt?.transport_condition ?? 'good',
    delivered_by: props.receipt?.delivered_by ?? '',
    notes: props.receipt?.notes ?? '',
});

const returnDueTouched = ref(Boolean(props.receipt?.return_due_date));
const selectedSupplier = computed(() => props.suppliers.find((s) => s.uuid === form.supplier_uuid) ?? null);
const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

watch(
    () => form.supplier_uuid,
    () => {
        if (props.method === 'post' && form.supply_scheme === 'dropping' && selectedSupplier.value) {
            if (selectedSupplier.value.default_retention_days !== null) {
                form.retention_days = String(selectedSupplier.value.default_retention_days);
                if (!returnDueTouched.value) {
                    form.return_due_date = addDaysToDateInput(
                        form.received_at,
                        selectedSupplier.value.default_retention_days,
                    );
                }
            }
        }
    },
);

watch(
    () => [form.retention_days, form.received_at, form.supply_scheme] as const,
    ([retention, receivedAt, scheme]) => {
        if (scheme === 'dropping' && !returnDueTouched.value) {
            const days = Number(retention);
            if (Number.isInteger(days) && days > 0) {
                form.return_due_date = addDaysToDateInput(receivedAt, days);
            }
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
            <p class="font-semibold">Periksa kembali isian berikut:</p>
            <ul class="mt-1 list-disc pl-5 text-xs">
                <li v-for="[field, message] in errorEntries" :key="field">{{ message }}</li>
            </ul>
        </div>

        <div
            v-if="receiptVerificationMode"
            class="rounded-xl border border-zinc-200 bg-zinc-50 px-4 py-3 text-xs text-zinc-700"
        >
            Mode SOP RS saat ini:
            <span class="font-semibold text-zinc-900">
                {{
                    receiptVerificationMode === 'direct_available'
                        ? '1 Tahap (Langsung Tersedia)'
                        : '2 Tahap (Draft -> Verifikasi Double-Check)'
                }}
            </span>
        </div>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
            <div>
                <label for="receipt-supplier" class="block text-sm font-medium text-zinc-800">
                    Asal Darah (UTD Pengirim) <span class="text-red-600">*</span>
                </label>
                <select
                    id="receipt-supplier"
                    v-model="form.supplier_uuid"
                    name="supplier_uuid"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <option value="" disabled>Pilih UTD PMI / Penyedia</option>
                    <option v-for="supplier in suppliers" :key="supplier.uuid" :value="supplier.uuid">
                        {{ supplier.name }}{{ supplier.facility_code ? ` (${supplier.facility_code})` : '' }}
                    </option>
                </select>
                <p v-if="selectedSupplier?.default_retention_days" class="mt-1 text-xs text-zinc-600">
                    Kebijakan PKS: batas tinggal {{ selectedSupplier.default_retention_days }} hari
                    <template v-if="selectedSupplier.default_return_before_expiry_days">
                        &middot; retur min. {{ selectedSupplier.default_return_before_expiry_days }} hari sebelum
                        kedaluwarsa
                    </template>
                </p>
            </div>

            <div>
                <label for="receipt-delivery-note" class="block text-sm font-medium text-zinc-800">
                    Nomor Surat Jalan / Dropping UTD
                </label>
                <input
                    id="receipt-delivery-note"
                    v-model="form.delivery_note_number"
                    name="delivery_note_number"
                    type="text"
                    maxlength="100"
                    placeholder="Contoh: SJ-PMI/2026/1201"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>
        </div>

        <fieldset class="space-y-3">
            <legend class="text-sm font-medium text-zinc-800">Skema Pasokan <span class="text-red-600">*</span></legend>
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <label
                    v-for="option in SUPPLY_SCHEME_OPTIONS"
                    :key="option.value"
                    class="flex cursor-pointer items-start gap-3 rounded-xl border p-3.5 transition"
                    :class="
                        form.supply_scheme === option.value
                            ? 'border-red-500 bg-red-50/50 ring-1 ring-red-500'
                            : 'border-zinc-200 bg-white hover:border-zinc-300'
                    "
                >
                    <input
                        v-model="form.supply_scheme"
                        name="supply_scheme"
                        type="radio"
                        :value="option.value"
                        class="mt-1 size-4 shrink-0 accent-red-600"
                    />
                    <span>
                        <span class="block text-sm font-semibold text-zinc-900">{{ option.label }}</span>
                        <span class="mt-0.5 block text-xs text-zinc-600">{{ option.hint }}</span>
                    </span>
                </label>
            </div>
        </fieldset>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-3">
            <div>
                <label for="receipt-received-at" class="block text-sm font-medium text-zinc-800">
                    Waktu Diterima (UTC) <span class="text-red-600">*</span>
                </label>
                <input
                    id="receipt-received-at"
                    v-model="form.received_at"
                    name="received_at"
                    type="datetime-local"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>

            <div>
                <label for="receipt-temp" class="block text-sm font-medium text-zinc-800"
                    >Suhu Cool Box Tiba (°C)</label
                >
                <input
                    id="receipt-temp"
                    v-model="form.arrival_temp_c"
                    name="arrival_temp_c"
                    type="number"
                    step="0.01"
                    min="-100"
                    max="60"
                    placeholder="Contoh: 4.50"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
                <p class="mt-1 text-xs text-zinc-500">Standar datang WB/PRC: 2–10°C; TC: 20–24°C.</p>
            </div>

            <div>
                <label for="receipt-condition" class="block text-sm font-medium text-zinc-800">
                    Kondisi Rantai Dingin <span class="text-red-600">*</span>
                </label>
                <select
                    id="receipt-condition"
                    v-model="form.transport_condition"
                    name="transport_condition"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <option v-for="option in TRANSPORT_CONDITION_OPTIONS" :key="option.value" :value="option.value">
                        {{ option.label }}
                    </option>
                </select>
            </div>
        </div>

        <div
            v-if="form.supply_scheme === 'dropping'"
            class="grid grid-cols-1 gap-6 rounded-xl border border-zinc-200 bg-zinc-50/70 p-4 sm:grid-cols-2"
        >
            <div>
                <label for="receipt-retention-days" class="block text-sm font-medium text-zinc-800">
                    Batas Lama Tinggal (Hari)
                </label>
                <input
                    id="receipt-retention-days"
                    v-model="form.retention_days"
                    name="retention_days"
                    type="number"
                    min="1"
                    max="365"
                    placeholder="Otomatis dari PKS atau isi manual"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>

            <div>
                <label for="receipt-return-due" class="block text-sm font-medium text-zinc-800">
                    Tanggal Jatuh Tempo Retur ke PMI
                </label>
                <input
                    id="receipt-return-due"
                    v-model="form.return_due_date"
                    name="return_due_date"
                    type="date"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    @input="returnDueTouched = true"
                />
                <p class="mt-1 text-xs text-zinc-500">
                    Tanggal acuan kapan kantong dropping wajib dikembalikan ke UTD PMI jika belum terpakai.
                </p>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
            <div>
                <label for="receipt-delivered-by" class="block text-sm font-medium text-zinc-800">
                    Petugas / Kurir Pengantar UTD
                </label>
                <input
                    id="receipt-delivered-by"
                    v-model="form.delivered_by"
                    name="delivered_by"
                    type="text"
                    maxlength="150"
                    placeholder="Nama pengantar dari UTD PMI"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>

            <div>
                <label for="receipt-notes" class="block text-sm font-medium text-zinc-800">Catatan</label>
                <input
                    id="receipt-notes"
                    v-model="form.notes"
                    name="notes"
                    type="text"
                    maxlength="1000"
                    placeholder="Catatan kondisi ice pack, segel, atau surat jalan..."
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                />
            </div>
        </div>

        <div class="flex flex-col-reverse gap-3 border-t border-zinc-200 pt-6 sm:flex-row sm:justify-end">
            <Link
                :href="cancelHref"
                class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100"
            >
                Batal
            </Link>
            <AppButton type="submit" variant="primary" :loading="form.processing">
                {{ form.processing ? 'Menyimpan...' : submitLabel }}
            </AppButton>
        </div>
    </form>
</template>
