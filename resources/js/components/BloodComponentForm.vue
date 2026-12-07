<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { getStorageTypeMeta, STORAGE_TYPE_OPTIONS } from '@/lib/storageTypes';
import type { BloodComponent, StorageType } from '@/types';

const props = withDefaults(
    defineProps<{
        component?: BloodComponent;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        component: undefined,
    },
);

const initialType: StorageType = props.component?.required_storage_type ?? 'chiller';
const initialTypeMeta = getStorageTypeMeta(initialType);

const form = useForm<{
    code: string;
    name: string;
    isbt_code: string;
    required_storage_type: StorageType;
    min_temp_c: string;
    max_temp_c: string;
    default_shelf_life_days: string;
    default_volume_ml: string;
    min_stock_threshold: string;
    is_returnable: boolean;
    is_active: boolean;
    description: string;
}>({
    code: props.component?.code ?? '',
    name: props.component?.name ?? '',
    isbt_code: props.component?.isbt_code ?? '',
    required_storage_type: initialType,
    min_temp_c: props.component?.min_temp_c ?? initialTypeMeta.defaultMinTemp,
    max_temp_c: props.component?.max_temp_c ?? initialTypeMeta.defaultMaxTemp,
    default_shelf_life_days:
        props.component?.default_shelf_life_days !== undefined ? String(props.component.default_shelf_life_days) : '35',
    default_volume_ml:
        props.component?.default_volume_ml !== null && props.component?.default_volume_ml !== undefined
            ? String(props.component.default_volume_ml)
            : '',
    min_stock_threshold:
        props.component?.min_stock_threshold !== undefined ? String(props.component.min_stock_threshold) : '5',
    is_returnable: props.component?.is_returnable ?? true,
    is_active: props.component?.is_active ?? true,
    description: props.component?.description ?? '',
});

const codeInput = ref<HTMLInputElement | null>(null);
const nameInput = ref<HTMLInputElement | null>(null);
const isbtCodeInput = ref<HTMLInputElement | null>(null);
const minTempInput = ref<HTMLInputElement | null>(null);
const maxTempInput = ref<HTMLInputElement | null>(null);
const shelfLifeInput = ref<HTMLInputElement | null>(null);
const volumeInput = ref<HTMLInputElement | null>(null);
const minStockInput = ref<HTMLInputElement | null>(null);
const descriptionInput = ref<HTMLTextAreaElement | null>(null);
const tempTouched = ref(Boolean(props.component));

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

function onStorageTypeChange() {
    form.clearErrors('required_storage_type');
    if (props.method === 'post' && !tempTouched.value) {
        const meta = getStorageTypeMeta(form.required_storage_type);
        form.min_temp_c = meta.defaultMinTemp;
        form.max_temp_c = meta.defaultMaxTemp;
    }
}

function focusFirstError(errors: Record<string, string>) {
    if (errors.code) {
        codeInput.value?.focus();
    } else if (errors.name) {
        nameInput.value?.focus();
    } else if (errors.isbt_code) {
        isbtCodeInput.value?.focus();
    } else if (errors.min_temp_c) {
        minTempInput.value?.focus();
    } else if (errors.max_temp_c) {
        maxTempInput.value?.focus();
    } else if (errors.default_shelf_life_days) {
        shelfLifeInput.value?.focus();
    } else if (errors.default_volume_ml) {
        volumeInput.value?.focus();
    } else if (errors.min_stock_threshold) {
        minStockInput.value?.focus();
    } else if (errors.description) {
        descriptionInput.value?.focus();
    }
}

function submit() {
    const options = {
        preserveScroll: true,
        onError: (errors: Record<string, string>) => {
            focusFirstError(errors);
        },
    };

    if (props.method === 'put') {
        form.put(props.action, options);
    } else {
        form.post(props.action, options);
    }
}
</script>

<template>
    <form
        :action="action"
        method="post"
        aria-labelledby="blood-component-form-heading"
        class="space-y-6"
        @submit.prevent="submit"
    >
        <div
            v-if="errorEntries.length > 0"
            role="alert"
            aria-live="assertive"
            class="rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
        >
            <p class="font-semibold">Periksa kembali data berikut:</p>
            <ul class="mt-1 list-disc pl-5 text-xs">
                <li v-for="[field, message] in errorEntries" :key="field">{{ message }}</li>
            </ul>
        </div>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-3">
            <div>
                <label for="component-code" class="block text-sm font-medium text-zinc-800">
                    Kode Komponen <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="component-code"
                    ref="codeInput"
                    v-model="form.code"
                    name="code"
                    type="text"
                    required
                    maxlength="20"
                    :aria-invalid="Boolean(form.errors.code)"
                    placeholder="Contoh: PRC"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase placeholder:font-sans placeholder:normal-case placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.code ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('code')"
                />
                <p class="mt-1 text-xs text-zinc-500">Singkatan unik (huruf kapital, angka, garis bawah).</p>
                <p v-if="form.errors.code" class="mt-1 text-xs font-medium text-red-600">{{ form.errors.code }}</p>
            </div>

            <div>
                <label for="component-name" class="block text-sm font-medium text-zinc-800">
                    Nama Komponen Darah <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="component-name"
                    ref="nameInput"
                    v-model="form.name"
                    name="name"
                    type="text"
                    required
                    maxlength="120"
                    :aria-invalid="Boolean(form.errors.name)"
                    placeholder="Contoh: Packed Red Cells"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.name ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('name')"
                />
                <p v-if="form.errors.name" class="mt-1 text-xs font-medium text-red-600">{{ form.errors.name }}</p>
            </div>

            <div>
                <label for="component-isbt" class="block text-sm font-medium text-zinc-800">Kode ISBT 128</label>
                <input
                    id="component-isbt"
                    ref="isbtCodeInput"
                    v-model="form.isbt_code"
                    name="isbt_code"
                    type="text"
                    maxlength="16"
                    :aria-invalid="Boolean(form.errors.isbt_code)"
                    placeholder="Contoh: E0325"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase placeholder:font-sans placeholder:normal-case placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.isbt_code ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('isbt_code')"
                />
                <p class="mt-1 text-xs text-zinc-500">Opsional. Referensi barcode produk internasional.</p>
                <p v-if="form.errors.isbt_code" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.isbt_code }}
                </p>
            </div>
        </div>

        <div class="rounded-xl border border-zinc-200 bg-zinc-50/70 p-4 sm:p-5">
            <h2 class="text-sm font-semibold text-zinc-900">Aturan Penyimpanan &amp; Suhu Wajib</h2>
            <p class="mt-0.5 text-xs text-zinc-600">
                Menentukan tipe unit penyimpanan yang diizinkan serta batas suhu aman komponen ini.
            </p>

            <div class="mt-4 grid grid-cols-1 gap-5 sm:grid-cols-3">
                <div>
                    <label for="component-storage-type" class="block text-sm font-medium text-zinc-800">
                        Tipe Penyimpanan Wajib <span class="text-red-600" aria-hidden="true">*</span>
                    </label>
                    <select
                        id="component-storage-type"
                        v-model="form.required_storage_type"
                        name="required_storage_type"
                        required
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        @change="onStorageTypeChange"
                    >
                        <option v-for="option in STORAGE_TYPE_OPTIONS" :key="option.value" :value="option.value">
                            {{ option.label }}
                        </option>
                    </select>
                </div>

                <div>
                    <label for="component-min-temp" class="block text-sm font-medium text-zinc-800">
                        Suhu Minimum (°C) <span class="text-red-600" aria-hidden="true">*</span>
                    </label>
                    <input
                        id="component-min-temp"
                        ref="minTempInput"
                        v-model="form.min_temp_c"
                        name="min_temp_c"
                        type="number"
                        step="0.01"
                        min="-100"
                        max="60"
                        required
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.min_temp_c ? 'border-red-500 ring-1 ring-red-500' : ''"
                        @input="
                            tempTouched = true;
                            form.clearErrors('min_temp_c');
                        "
                    />
                    <p v-if="form.errors.min_temp_c" class="mt-1 text-xs font-medium text-red-600">
                        {{ form.errors.min_temp_c }}
                    </p>
                </div>

                <div>
                    <label for="component-max-temp" class="block text-sm font-medium text-zinc-800">
                        Suhu Maksimum (°C) <span class="text-red-600" aria-hidden="true">*</span>
                    </label>
                    <input
                        id="component-max-temp"
                        ref="maxTempInput"
                        v-model="form.max_temp_c"
                        name="max_temp_c"
                        type="number"
                        step="0.01"
                        min="-100"
                        max="60"
                        required
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.max_temp_c ? 'border-red-500 ring-1 ring-red-500' : ''"
                        @input="
                            tempTouched = true;
                            form.clearErrors('max_temp_c');
                        "
                    />
                    <p v-if="form.errors.max_temp_c" class="mt-1 text-xs font-medium text-red-600">
                        {{ form.errors.max_temp_c }}
                    </p>
                </div>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-3">
            <div>
                <label for="component-shelf-life" class="block text-sm font-medium text-zinc-800">
                    Masa Simpan Default (Hari) <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="component-shelf-life"
                    ref="shelfLifeInput"
                    v-model="form.default_shelf_life_days"
                    name="default_shelf_life_days"
                    type="number"
                    min="1"
                    max="3650"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.default_shelf_life_days ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('default_shelf_life_days')"
                />
                <p v-if="form.errors.default_shelf_life_days" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.default_shelf_life_days }}
                </p>
            </div>

            <div>
                <label for="component-volume" class="block text-sm font-medium text-zinc-800">
                    Volume Standar (mL)
                </label>
                <input
                    id="component-volume"
                    ref="volumeInput"
                    v-model="form.default_volume_ml"
                    name="default_volume_ml"
                    type="number"
                    min="1"
                    max="2000"
                    placeholder="Contoh: 250"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.default_volume_ml ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('default_volume_ml')"
                />
                <p v-if="form.errors.default_volume_ml" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.default_volume_ml }}
                </p>
            </div>

            <div>
                <label for="component-min-stock" class="block text-sm font-medium text-zinc-800">
                    Ambang Stok Kritis (Kantong) <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="component-min-stock"
                    ref="minStockInput"
                    v-model="form.min_stock_threshold"
                    name="min_stock_threshold"
                    type="number"
                    min="0"
                    max="10000"
                    required
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.min_stock_threshold ? 'border-red-500 ring-1 ring-red-500' : ''"
                    @input="form.clearErrors('min_stock_threshold')"
                />
                <p v-if="form.errors.min_stock_threshold" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.min_stock_threshold }}
                </p>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <label
                class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-white p-4 hover:bg-zinc-50/70"
            >
                <input
                    v-model="form.is_returnable"
                    name="is_returnable"
                    type="checkbox"
                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                />
                <span>
                    <span class="block text-sm font-medium text-zinc-900">Mendukung Rotasi Retur ke UTD PMI</span>
                    <span class="mt-0.5 block text-xs text-zinc-600">
                        Aktifkan jika komponen ini boleh dijadwalkan pengembaliannya ke PMI sebelum kedaluwarsa.
                    </span>
                </span>
            </label>

            <label
                class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-white p-4 hover:bg-zinc-50/70"
            >
                <input
                    v-model="form.is_active"
                    name="is_active"
                    type="checkbox"
                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                />
                <span>
                    <span class="block text-sm font-medium text-zinc-900">Komponen Aktif Digunakan</span>
                    <span class="mt-0.5 block text-xs text-zinc-600">
                        Hanya komponen aktif yang muncul pada formulir penerimaan dan stok darah.
                    </span>
                </span>
            </label>
        </div>

        <div>
            <label for="component-description" class="block text-sm font-medium text-zinc-800">Deskripsi</label>
            <textarea
                id="component-description"
                ref="descriptionInput"
                v-model="form.description"
                name="description"
                rows="3"
                maxlength="1000"
                placeholder="Catatan klinis atau spesifikasi pengawet/antikoagulan..."
                class="mt-1.5 block w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                :class="form.errors.description ? 'border-red-500 ring-1 ring-red-500' : ''"
                @input="form.clearErrors('description')"
            />
            <p v-if="form.errors.description" class="mt-1 text-xs font-medium text-red-600">
                {{ form.errors.description }}
            </p>
        </div>

        <div class="flex flex-col-reverse gap-3 border-t border-zinc-200 pt-6 sm:flex-row sm:justify-end">
            <Link
                :href="cancelHref"
                class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
            >
                Batal
            </Link>
            <AppButton type="submit" variant="primary" :loading="form.processing">
                {{ form.processing ? 'Menyimpan...' : submitLabel }}
            </AppButton>
        </div>
    </form>
</template>
