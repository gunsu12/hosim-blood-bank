<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import RegionSelector, { type RegionErrorField } from '@/components/RegionSelector.vue';
import { SUPPLIER_TYPE_OPTIONS } from '@/lib/supplierTypes';
import type { AdministrativeRegionOption, Supplier, SupplierType } from '@/types';

const props = withDefaults(
    defineProps<{
        supplier?: Supplier;
        provinces: AdministrativeRegionOption[];
        initialCities?: AdministrativeRegionOption[];
        initialDistricts?: AdministrativeRegionOption[];
        initialVillages?: AdministrativeRegionOption[];
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        supplier: undefined,
        initialCities: () => [],
        initialDistricts: () => [],
        initialVillages: () => [],
    },
);

const form = useForm<{
    name: string;
    facility_code: string;
    supplier_type: SupplierType;
    is_active: boolean;
    pks_number: string;
    pks_valid_until: string;
    default_retention_days: string;
    default_return_before_expiry_days: string;
    return_policy_notes: string;
    province_code: string;
    city_code: string;
    district_code: string;
    village_code: string;
    postal_code: string;
    rt: string;
    rw: string;
    addresses: string;
    contact_person: string;
    call_center: string;
    whatsapp: string;
    email: string;
    website: string;
    latitude: string;
    longitude: string;
}>({
    name: props.supplier?.name ?? '',
    facility_code: props.supplier?.facility_code ?? '',
    supplier_type: props.supplier?.supplier_type ?? 'utd_pmi',
    is_active: props.supplier?.is_active ?? true,
    pks_number: props.supplier?.pks_number ?? '',
    pks_valid_until: props.supplier?.pks_valid_until ?? '',
    default_retention_days:
        props.supplier?.default_retention_days !== null && props.supplier?.default_retention_days !== undefined
            ? String(props.supplier.default_retention_days)
            : '',
    default_return_before_expiry_days:
        props.supplier?.default_return_before_expiry_days !== null &&
        props.supplier?.default_return_before_expiry_days !== undefined
            ? String(props.supplier.default_return_before_expiry_days)
            : '',
    return_policy_notes: props.supplier?.return_policy_notes ?? '',
    province_code: props.supplier?.province_code ?? '',
    city_code: props.supplier?.city_code ?? '',
    district_code: props.supplier?.district_code ?? '',
    village_code: props.supplier?.village_code ?? '',
    postal_code: props.supplier?.postal_code ?? '',
    rt: props.supplier?.rt ?? '',
    rw: props.supplier?.rw ?? '',
    addresses: props.supplier?.addresses ?? '',
    contact_person: props.supplier?.contact_person ?? '',
    call_center: props.supplier?.call_center ?? '',
    whatsapp: props.supplier?.whatsapp ?? '',
    email: props.supplier?.email ?? '',
    website: props.supplier?.website ?? '',
    latitude: props.supplier?.latitude ?? '',
    longitude: props.supplier?.longitude ?? '',
});

const nameInput = ref<HTMLInputElement | null>(null);
const facilityCodeInput = ref<HTMLInputElement | null>(null);
const pksNumberInput = ref<HTMLInputElement | null>(null);
const pksValidUntilInput = ref<HTMLInputElement | null>(null);
const defaultRetentionDaysInput = ref<HTMLInputElement | null>(null);
const defaultReturnBeforeExpiryInput = ref<HTMLInputElement | null>(null);
const returnPolicyNotesInput = ref<HTMLTextAreaElement | null>(null);
const regionSelectorRef = ref<InstanceType<typeof RegionSelector> | null>(null);
const addressesInput = ref<HTMLTextAreaElement | null>(null);
const contactPersonInput = ref<HTMLInputElement | null>(null);
const callCenterInput = ref<HTMLInputElement | null>(null);
const whatsappInput = ref<HTMLInputElement | null>(null);
const emailInput = ref<HTMLInputElement | null>(null);
const websiteInput = ref<HTMLInputElement | null>(null);
const latitudeInput = ref<HTMLInputElement | null>(null);
const longitudeInput = ref<HTMLInputElement | null>(null);

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));
const regionErrors = computed<Partial<Record<RegionErrorField, string>>>(() => ({
    province_code: form.errors.province_code,
    city_code: form.errors.city_code,
    district_code: form.errors.district_code,
    village_code: form.errors.village_code,
    postal_code: form.errors.postal_code,
    rt: form.errors.rt,
    rw: form.errors.rw,
}));

function focusFirstError(errors: Record<string, string>) {
    if (errors.name) {
        nameInput.value?.focus();
    } else if (errors.facility_code) {
        facilityCodeInput.value?.focus();
    } else if (errors.pks_number) {
        pksNumberInput.value?.focus();
    } else if (errors.pks_valid_until) {
        pksValidUntilInput.value?.focus();
    } else if (errors.default_retention_days) {
        defaultRetentionDaysInput.value?.focus();
    } else if (errors.default_return_before_expiry_days) {
        defaultReturnBeforeExpiryInput.value?.focus();
    } else if (errors.return_policy_notes) {
        returnPolicyNotesInput.value?.focus();
    } else if (errors.province_code) {
        regionSelectorRef.value?.focusField('province_code');
    } else if (errors.city_code) {
        regionSelectorRef.value?.focusField('city_code');
    } else if (errors.district_code) {
        regionSelectorRef.value?.focusField('district_code');
    } else if (errors.village_code) {
        regionSelectorRef.value?.focusField('village_code');
    } else if (errors.postal_code) {
        regionSelectorRef.value?.focusField('postal_code');
    } else if (errors.rt) {
        regionSelectorRef.value?.focusField('rt');
    } else if (errors.rw) {
        regionSelectorRef.value?.focusField('rw');
    } else if (errors.addresses) {
        addressesInput.value?.focus();
    } else if (errors.contact_person) {
        contactPersonInput.value?.focus();
    } else if (errors.call_center) {
        callCenterInput.value?.focus();
    } else if (errors.whatsapp) {
        whatsappInput.value?.focus();
    } else if (errors.email) {
        emailInput.value?.focus();
    } else if (errors.website) {
        websiteInput.value?.focus();
    } else if (errors.latitude) {
        latitudeInput.value?.focus();
    } else if (errors.longitude) {
        longitudeInput.value?.focus();
    }
}

function onStatusChange() {
    form.clearErrors('is_active');
    if (!form.is_active) {
        form.clearErrors('pks_number', 'pks_valid_until');
    }
}

function submit() {
    if (!form.is_active) {
        form.pks_number = '';
        form.pks_valid_until = '';
    }

    const options = {
        onError: focusFirstError,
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
        aria-labelledby="supplier-form-heading"
        class="space-y-8"
        @submit.prevent="submit"
    >
        <div
            v-if="errorEntries.length > 0"
            role="alert"
            aria-live="polite"
            class="rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
        >
            <p class="font-semibold">Periksa kembali isian berikut:</p>
            <ul class="mt-1.5 list-disc space-y-1 pl-5">
                <li v-for="[field, message] in errorEntries" :key="field">
                    {{ message }}
                </li>
            </ul>
        </div>

        <div
            v-if="form.processing"
            role="status"
            aria-live="polite"
            class="space-y-2 rounded-xl border border-zinc-200 bg-zinc-50 px-4 py-3 text-xs font-medium text-zinc-700"
        >
            <p>Menyimpan data asal darah...</p>
            <AppSkeleton class="h-2 w-full rounded-full" />
        </div>

        <fieldset
            :disabled="form.processing"
            class="space-y-5 border-b border-zinc-200 pb-6 transition-opacity duration-150"
            :class="form.processing ? 'opacity-65' : ''"
        >
            <legend class="text-base font-semibold text-zinc-900">Informasi Utama</legend>

            <div>
                <label for="name" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Nama Asal Darah <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <input
                    id="name"
                    ref="nameInput"
                    v-model="form.name"
                    name="name"
                    type="text"
                    autocomplete="organization"
                    enterkeyhint="next"
                    required
                    maxlength="255"
                    :aria-invalid="Boolean(form.errors.name)"
                    :aria-describedby="form.errors.name ? 'name-error' : undefined"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.name ? 'border-red-600' : 'border-zinc-400'"
                    placeholder="Contoh: UTD PMI Kota Jakarta Pusat"
                    @input="form.clearErrors('name')"
                />
                <p
                    v-if="form.errors.name"
                    id="name-error"
                    role="alert"
                    class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                >
                    <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                        <path
                            fill-rule="evenodd"
                            d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                            clip-rule="evenodd"
                        />
                    </svg>
                    <span>{{ form.errors.name }}</span>
                </p>
            </div>

            <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                <div>
                    <label for="supplier_type" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Jenis Penyedia <span aria-hidden="true" class="text-red-600">*</span>
                    </label>
                    <select
                        id="supplier_type"
                        v-model="form.supplier_type"
                        name="supplier_type"
                        required
                        class="block min-h-12 w-full rounded-lg border border-zinc-400 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        @change="form.clearErrors('supplier_type')"
                    >
                        <option v-for="option in SUPPLIER_TYPE_OPTIONS" :key="option.value" :value="option.value">
                            {{ option.label }}
                        </option>
                    </select>
                </div>

                <div>
                    <label for="facility_code" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Kode Fasilitas / FIN (ISBT 128)
                    </label>
                    <input
                        id="facility_code"
                        ref="facilityCodeInput"
                        v-model="form.facility_code"
                        name="facility_code"
                        type="text"
                        spellcheck="false"
                        autocapitalize="characters"
                        autocorrect="off"
                        enterkeyhint="next"
                        maxlength="32"
                        :aria-invalid="Boolean(form.errors.facility_code)"
                        :aria-describedby="
                            form.errors.facility_code ? 'facility-code-help facility-code-error' : 'facility-code-help'
                        "
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 font-mono text-base text-zinc-900 uppercase placeholder:font-sans placeholder:normal-case placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.facility_code ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="Contoh: W3601 atau UTD-JKT01"
                        @input="form.clearErrors('facility_code')"
                    />
                    <p id="facility-code-help" class="mt-1.5 text-xs text-zinc-600">
                        Opsional. Kode unik fasilitas UTD (huruf kapital, angka, tanda hubung, atau garis bawah).
                    </p>
                    <p
                        v-if="form.errors.facility_code"
                        id="facility-code-error"
                        role="alert"
                        class="mt-1.5 text-sm font-medium text-red-700"
                    >
                        {{ form.errors.facility_code }}
                    </p>
                </div>
            </div>

            <div>
                <label for="addresses" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Alamat Lengkap <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <textarea
                    id="addresses"
                    ref="addressesInput"
                    v-model="form.addresses"
                    name="addresses"
                    rows="3"
                    autocomplete="street-address"
                    required
                    maxlength="1000"
                    :aria-invalid="Boolean(form.errors.addresses)"
                    :aria-describedby="form.errors.addresses ? 'addresses-error' : undefined"
                    class="block min-h-24 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.addresses ? 'border-red-600' : 'border-zinc-400'"
                    placeholder="Jl. Kramat Raya No. 47, Senen, Jakarta Pusat"
                    @input="form.clearErrors('addresses')"
                />
                <p
                    v-if="form.errors.addresses"
                    id="addresses-error"
                    role="alert"
                    class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                >
                    <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                        <path
                            fill-rule="evenodd"
                            d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                            clip-rule="evenodd"
                        />
                    </svg>
                    <span>{{ form.errors.addresses }}</span>
                </p>
            </div>

            <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                <fieldset class="space-y-2">
                    <legend class="text-sm font-medium text-zinc-900">
                        Status Kerja Sama <span aria-hidden="true" class="text-red-600">*</span>
                    </legend>
                    <div class="flex flex-wrap items-center gap-4 pt-1">
                        <div class="flex items-center gap-2">
                            <input
                                id="status-active"
                                v-model="form.is_active"
                                name="is_active"
                                type="radio"
                                :value="true"
                                class="size-4 border-zinc-400 accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                @change="onStatusChange"
                            />
                            <label for="status-active" class="cursor-pointer py-1.5 text-sm font-medium text-zinc-800">
                                Aktif
                            </label>
                        </div>

                        <div class="flex items-center gap-2">
                            <input
                                id="status-inactive"
                                v-model="form.is_active"
                                name="is_active"
                                type="radio"
                                :value="false"
                                class="size-4 border-zinc-400 accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                @change="onStatusChange"
                            />
                            <label
                                for="status-inactive"
                                class="cursor-pointer py-1.5 text-sm font-medium text-zinc-800"
                            >
                                Nonaktif
                            </label>
                        </div>
                    </div>
                </fieldset>

                <div v-if="form.is_active">
                    <label for="pks_number" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Nomor PKS <span aria-hidden="true" class="text-red-600">*</span>
                    </label>
                    <input
                        id="pks_number"
                        ref="pksNumberInput"
                        v-model="form.pks_number"
                        name="pks_number"
                        type="text"
                        spellcheck="false"
                        autocorrect="off"
                        enterkeyhint="next"
                        required
                        maxlength="100"
                        :aria-invalid="Boolean(form.errors.pks_number)"
                        :aria-describedby="
                            form.errors.pks_number ? 'pks-number-help pks-number-error' : 'pks-number-help'
                        "
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.pks_number ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="Contoh: 001/PKS/BDRS-PMI/2026"
                        @input="form.clearErrors('pks_number')"
                    />
                    <p id="pks-number-help" class="mt-1.5 text-xs text-zinc-600">
                        Wajib diisi saat status kerja sama Aktif.
                    </p>
                    <p
                        v-if="form.errors.pks_number"
                        id="pks-number-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.pks_number }}</span>
                    </p>
                </div>

                <div v-if="form.is_active" class="sm:col-span-2">
                    <label for="pks_valid_until" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Masa Berlaku PKS Sampai
                    </label>
                    <input
                        id="pks_valid_until"
                        ref="pksValidUntilInput"
                        v-model="form.pks_valid_until"
                        name="pks_valid_until"
                        type="date"
                        :aria-invalid="Boolean(form.errors.pks_valid_until)"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 sm:max-w-xs"
                        :class="form.errors.pks_valid_until ? 'border-red-600' : 'border-zinc-400'"
                        @input="form.clearErrors('pks_valid_until')"
                    />
                    <p v-if="form.errors.pks_valid_until" role="alert" class="mt-1.5 text-sm font-medium text-red-700">
                        {{ form.errors.pks_valid_until }}
                    </p>
                </div>
            </div>
        </fieldset>

        <fieldset
            :disabled="form.processing"
            class="space-y-5 border-b border-zinc-200 pb-6 transition-opacity duration-150"
            :class="form.processing ? 'opacity-65' : ''"
        >
            <legend class="text-base font-semibold text-zinc-900">Kebijakan PKS &amp; Retur Stok ke UTD</legend>
            <p class="text-xs text-zinc-600">
                Menentukan batas lama tinggal default darah dropping di BDRS sebelum dikembalikan ke UTD PMI untuk
                redistribusi ke RS lain.
            </p>

            <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                <div>
                    <label for="default_retention_days" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Batas Lama Tinggal Default (Hari)
                    </label>
                    <input
                        id="default_retention_days"
                        ref="defaultRetentionDaysInput"
                        v-model="form.default_retention_days"
                        name="default_retention_days"
                        type="number"
                        min="1"
                        max="365"
                        inputmode="numeric"
                        placeholder="Contoh: 7"
                        :aria-invalid="Boolean(form.errors.default_retention_days)"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.default_retention_days ? 'border-red-600' : 'border-zinc-400'"
                        @input="form.clearErrors('default_retention_days')"
                    />
                    <p class="mt-1.5 text-xs text-zinc-600">
                        Maksimal hari darah dropping disimpan di BDRS sejak tanggal diterima.
                    </p>
                    <p
                        v-if="form.errors.default_retention_days"
                        role="alert"
                        class="mt-1.5 text-sm font-medium text-red-700"
                    >
                        {{ form.errors.default_retention_days }}
                    </p>
                </div>

                <div>
                    <label
                        for="default_return_before_expiry_days"
                        class="mb-1.5 block text-sm font-medium text-zinc-900"
                    >
                        Minimal Sisa Umur Sebelum Kedaluwarsa (Hari)
                    </label>
                    <input
                        id="default_return_before_expiry_days"
                        ref="defaultReturnBeforeExpiryInput"
                        v-model="form.default_return_before_expiry_days"
                        name="default_return_before_expiry_days"
                        type="number"
                        min="1"
                        max="365"
                        inputmode="numeric"
                        placeholder="Contoh: 7"
                        :aria-invalid="Boolean(form.errors.default_return_before_expiry_days)"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.default_return_before_expiry_days ? 'border-red-600' : 'border-zinc-400'"
                        @input="form.clearErrors('default_return_before_expiry_days')"
                    />
                    <p class="mt-1.5 text-xs text-zinc-600">
                        Darah wajib diretur paling lambat sekian hari sebelum tanggal kedaluwarsa.
                    </p>
                    <p
                        v-if="form.errors.default_return_before_expiry_days"
                        role="alert"
                        class="mt-1.5 text-sm font-medium text-red-700"
                    >
                        {{ form.errors.default_return_before_expiry_days }}
                    </p>
                </div>
            </div>

            <div>
                <label for="return_policy_notes" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Catatan Ketentuan Retur PKS
                </label>
                <textarea
                    id="return_policy_notes"
                    ref="returnPolicyNotesInput"
                    v-model="form.return_policy_notes"
                    name="return_policy_notes"
                    rows="3"
                    maxlength="1000"
                    placeholder="Contoh: Retur dilakukan setiap hari Selasa & Jumat disertai log suhu chiller 7 hari terakhir."
                    :aria-invalid="Boolean(form.errors.return_policy_notes)"
                    class="block min-h-20 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.return_policy_notes ? 'border-red-600' : 'border-zinc-400'"
                    @input="form.clearErrors('return_policy_notes')"
                />
                <p v-if="form.errors.return_policy_notes" role="alert" class="mt-1.5 text-sm font-medium text-red-700">
                    {{ form.errors.return_policy_notes }}
                </p>
            </div>
        </fieldset>

        <fieldset
            :disabled="form.processing"
            class="space-y-5 border-b border-zinc-200 pb-6 transition-opacity duration-150"
            :class="form.processing ? 'opacity-65' : ''"
        >
            <legend class="text-base font-semibold text-zinc-900">Wilayah Administratif</legend>
            <RegionSelector
                ref="regionSelectorRef"
                v-model:province-code="form.province_code"
                v-model:city-code="form.city_code"
                v-model:district-code="form.district_code"
                v-model:village-code="form.village_code"
                v-model:postal-code="form.postal_code"
                v-model:rt="form.rt"
                v-model:rw="form.rw"
                :provinces="provinces"
                :initial-cities="initialCities"
                :initial-districts="initialDistricts"
                :initial-villages="initialVillages"
                :errors="regionErrors"
                @clear-error="(field) => form.clearErrors(field)"
            />
        </fieldset>

        <fieldset
            :disabled="form.processing"
            class="space-y-5 border-b border-zinc-200 pb-6 transition-opacity duration-150"
            :class="form.processing ? 'opacity-65' : ''"
        >
            <legend class="text-base font-semibold text-zinc-900">Kontak &amp; Kanal Digital</legend>

            <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                <div>
                    <label for="contact_person" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Contact Person
                    </label>
                    <input
                        id="contact_person"
                        ref="contactPersonInput"
                        v-model="form.contact_person"
                        name="contact_person"
                        type="text"
                        autocomplete="name"
                        enterkeyhint="next"
                        maxlength="255"
                        :aria-invalid="Boolean(form.errors.contact_person)"
                        :aria-describedby="form.errors.contact_person ? 'contact-person-error' : undefined"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.contact_person ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="Nama PIC atau petugas penghubung"
                        @input="form.clearErrors('contact_person')"
                    />
                    <p
                        v-if="form.errors.contact_person"
                        id="contact-person-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.contact_person }}</span>
                    </p>
                </div>

                <div>
                    <label for="call_center" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Call Center
                    </label>
                    <input
                        id="call_center"
                        ref="callCenterInput"
                        v-model="form.call_center"
                        name="call_center"
                        type="tel"
                        inputmode="tel"
                        autocomplete="tel"
                        enterkeyhint="next"
                        maxlength="50"
                        :aria-invalid="Boolean(form.errors.call_center)"
                        :aria-describedby="form.errors.call_center ? 'call-center-error' : undefined"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.call_center ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="Contoh: 021-3906666"
                        @input="form.clearErrors('call_center')"
                    />
                    <p
                        v-if="form.errors.call_center"
                        id="call-center-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.call_center }}</span>
                    </p>
                </div>

                <div>
                    <label for="whatsapp" class="mb-1.5 block text-sm font-medium text-zinc-900"> WhatsApp </label>
                    <input
                        id="whatsapp"
                        ref="whatsappInput"
                        v-model="form.whatsapp"
                        name="whatsapp"
                        type="tel"
                        inputmode="tel"
                        autocomplete="tel"
                        enterkeyhint="next"
                        maxlength="50"
                        :aria-invalid="Boolean(form.errors.whatsapp)"
                        :aria-describedby="form.errors.whatsapp ? 'whatsapp-error' : undefined"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.whatsapp ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="Contoh: 081234567890"
                        @input="form.clearErrors('whatsapp')"
                    />
                    <p
                        v-if="form.errors.whatsapp"
                        id="whatsapp-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.whatsapp }}</span>
                    </p>
                </div>

                <div>
                    <label for="email" class="mb-1.5 block text-sm font-medium text-zinc-900"> Email </label>
                    <input
                        id="email"
                        ref="emailInput"
                        v-model="form.email"
                        name="email"
                        type="email"
                        autocomplete="email"
                        spellcheck="false"
                        autocapitalize="none"
                        autocorrect="off"
                        enterkeyhint="next"
                        maxlength="255"
                        :aria-invalid="Boolean(form.errors.email)"
                        :aria-describedby="form.errors.email ? 'email-error' : undefined"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.email ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="kontak@utd-pmi.or.id"
                        @input="form.clearErrors('email')"
                    />
                    <p
                        v-if="form.errors.email"
                        id="email-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.email }}</span>
                    </p>
                </div>

                <div class="sm:col-span-2">
                    <label for="website" class="mb-1.5 block text-sm font-medium text-zinc-900"> Website </label>
                    <input
                        id="website"
                        ref="websiteInput"
                        v-model="form.website"
                        name="website"
                        type="url"
                        autocomplete="url"
                        spellcheck="false"
                        autocapitalize="none"
                        autocorrect="off"
                        enterkeyhint="next"
                        maxlength="255"
                        :aria-invalid="Boolean(form.errors.website)"
                        :aria-describedby="form.errors.website ? 'website-help website-error' : 'website-help'"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.website ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="https://pmi.or.id"
                        @input="form.clearErrors('website')"
                    />
                    <p id="website-help" class="mt-1.5 text-xs text-zinc-600">
                        Contoh: https://pmi.or.id (diawali http:// atau https://).
                    </p>
                    <p
                        v-if="form.errors.website"
                        id="website-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.website }}</span>
                    </p>
                </div>
            </div>
        </fieldset>

        <fieldset
            :disabled="form.processing"
            class="space-y-4 transition-opacity duration-150"
            :class="form.processing ? 'opacity-65' : ''"
        >
            <legend class="text-base font-semibold text-zinc-900">Koordinat Lokasi</legend>
            <p id="coordinates-help" class="text-xs text-zinc-600">
                Opsional. Contoh: -6.200000 dan 106.816666 untuk menautkan titik lokasi di peta.
            </p>

            <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
                <div>
                    <label for="latitude" class="mb-1.5 block text-sm font-medium text-zinc-900"> Latitude </label>
                    <input
                        id="latitude"
                        ref="latitudeInput"
                        v-model="form.latitude"
                        name="latitude"
                        type="text"
                        inputmode="decimal"
                        spellcheck="false"
                        autocapitalize="none"
                        autocorrect="off"
                        enterkeyhint="next"
                        maxlength="50"
                        :aria-invalid="Boolean(form.errors.latitude)"
                        :aria-describedby="
                            form.errors.latitude ? 'coordinates-help latitude-error' : 'coordinates-help'
                        "
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.latitude ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="-6.200000"
                        @input="form.clearErrors('latitude')"
                    />
                    <p
                        v-if="form.errors.latitude"
                        id="latitude-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.latitude }}</span>
                    </p>
                </div>

                <div>
                    <label for="longitude" class="mb-1.5 block text-sm font-medium text-zinc-900"> Longitude </label>
                    <input
                        id="longitude"
                        ref="longitudeInput"
                        v-model="form.longitude"
                        name="longitude"
                        type="text"
                        inputmode="decimal"
                        spellcheck="false"
                        autocapitalize="none"
                        autocorrect="off"
                        enterkeyhint="done"
                        maxlength="50"
                        :aria-invalid="Boolean(form.errors.longitude)"
                        :aria-describedby="
                            form.errors.longitude ? 'coordinates-help longitude-error' : 'coordinates-help'
                        "
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.longitude ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="106.816666"
                        @input="form.clearErrors('longitude')"
                    />
                    <p
                        v-if="form.errors.longitude"
                        id="longitude-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.longitude }}</span>
                    </p>
                </div>
            </div>
        </fieldset>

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
