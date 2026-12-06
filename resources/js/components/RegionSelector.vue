<script setup lang="ts">
import { onUnmounted, ref } from 'vue';

import AppSkeleton from '@/components/AppSkeleton.vue';
import type { AdministrativeRegionOption } from '@/types';

export type RegionErrorField =
    | 'province_code'
    | 'city_code'
    | 'district_code'
    | 'village_code'
    | 'postal_code'
    | 'rt'
    | 'rw';

const props = withDefaults(
    defineProps<{
        provinces: AdministrativeRegionOption[];
        initialCities?: AdministrativeRegionOption[];
        initialDistricts?: AdministrativeRegionOption[];
        initialVillages?: AdministrativeRegionOption[];
        errors?: Partial<Record<RegionErrorField, string>>;
    }>(),
    {
        initialCities: () => [],
        initialDistricts: () => [],
        initialVillages: () => [],
        errors: () => ({}),
    },
);

const emit = defineEmits<{
    clearError: [field: RegionErrorField];
}>();

const provinceCode = defineModel<string>('provinceCode', { required: true });
const cityCode = defineModel<string>('cityCode', { required: true });
const districtCode = defineModel<string>('districtCode', { required: true });
const villageCode = defineModel<string>('villageCode', { required: true });
const postalCode = defineModel<string>('postalCode', { required: true });
const rt = defineModel<string>('rt', { required: true });
const rw = defineModel<string>('rw', { required: true });

const cities = ref<AdministrativeRegionOption[]>(props.initialCities);
const districts = ref<AdministrativeRegionOption[]>(props.initialDistricts);
const villages = ref<AdministrativeRegionOption[]>(props.initialVillages);

const loadingCities = ref(false);
const loadingDistricts = ref(false);
const loadingVillages = ref(false);
const fetchError = ref<string | null>(null);

const provinceSelect = ref<HTMLSelectElement | null>(null);
const citySelect = ref<HTMLSelectElement | null>(null);
const districtSelect = ref<HTMLSelectElement | null>(null);
const villageSelect = ref<HTMLSelectElement | null>(null);
const postalCodeInput = ref<HTMLInputElement | null>(null);
const rtInput = ref<HTMLInputElement | null>(null);
const rwInput = ref<HTMLInputElement | null>(null);

let cityController: AbortController | null = null;
let districtController: AbortController | null = null;
let villageController: AbortController | null = null;

async function fetchChildren(parentCode: string, controller: AbortController): Promise<AdministrativeRegionOption[]> {
    const response = await fetch(`/administrative-regions?parent_code=${encodeURIComponent(parentCode)}`, {
        headers: { Accept: 'application/json' },
        signal: controller.signal,
    });

    if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
    }

    return (await response.json()) as AdministrativeRegionOption[];
}

async function onProvinceChange() {
    emit('clearError', 'province_code');
    emit('clearError', 'city_code');
    emit('clearError', 'district_code');
    emit('clearError', 'village_code');
    fetchError.value = null;

    cityController?.abort();
    districtController?.abort();
    villageController?.abort();

    cityCode.value = '';
    districtCode.value = '';
    villageCode.value = '';
    cities.value = [];
    districts.value = [];
    villages.value = [];

    if (!provinceCode.value) return;

    cityController = new AbortController();
    loadingCities.value = true;

    try {
        cities.value = await fetchChildren(provinceCode.value, cityController);
    } catch (error) {
        if (!(error instanceof DOMException && error.name === 'AbortError')) {
            fetchError.value = 'Gagal memuat daftar kabupaten/kota. Silakan coba pilih ulang provinsi.';
        }
    } finally {
        loadingCities.value = false;
    }
}

async function onCityChange() {
    emit('clearError', 'city_code');
    emit('clearError', 'district_code');
    emit('clearError', 'village_code');
    fetchError.value = null;

    districtController?.abort();
    villageController?.abort();

    districtCode.value = '';
    villageCode.value = '';
    districts.value = [];
    villages.value = [];

    if (!cityCode.value) return;

    districtController = new AbortController();
    loadingDistricts.value = true;

    try {
        districts.value = await fetchChildren(cityCode.value, districtController);
    } catch (error) {
        if (!(error instanceof DOMException && error.name === 'AbortError')) {
            fetchError.value = 'Gagal memuat daftar kecamatan. Silakan coba pilih ulang kabupaten/kota.';
        }
    } finally {
        loadingDistricts.value = false;
    }
}

async function onDistrictChange() {
    emit('clearError', 'district_code');
    emit('clearError', 'village_code');
    fetchError.value = null;

    villageController?.abort();

    villageCode.value = '';
    villages.value = [];

    if (!districtCode.value) return;

    villageController = new AbortController();
    loadingVillages.value = true;

    try {
        villages.value = await fetchChildren(districtCode.value, villageController);
    } catch (error) {
        if (!(error instanceof DOMException && error.name === 'AbortError')) {
            fetchError.value = 'Gagal memuat daftar kelurahan/desa. Silakan coba pilih ulang kecamatan.';
        }
    } finally {
        loadingVillages.value = false;
    }
}

function onVillageChange() {
    emit('clearError', 'village_code');

    const selected = villages.value.find((item) => item.code === villageCode.value);
    if (selected?.postal_code) {
        postalCode.value = selected.postal_code;
        emit('clearError', 'postal_code');
    }
}

function focusField(field: RegionErrorField) {
    switch (field) {
        case 'province_code':
            provinceSelect.value?.focus();
            break;
        case 'city_code':
            citySelect.value?.focus();
            break;
        case 'district_code':
            districtSelect.value?.focus();
            break;
        case 'village_code':
            villageSelect.value?.focus();
            break;
        case 'postal_code':
            postalCodeInput.value?.focus();
            break;
        case 'rt':
            rtInput.value?.focus();
            break;
        case 'rw':
            rwInput.value?.focus();
            break;
    }
}

defineExpose({ focusField });

onUnmounted(() => {
    cityController?.abort();
    districtController?.abort();
    villageController?.abort();
});
</script>

<template>
    <div class="space-y-5">
        <p
            v-if="provinces.length === 0"
            class="rounded-lg border border-amber-300 bg-amber-50 px-3.5 py-2.5 text-xs text-amber-900"
        >
            Data master wilayah belum tersedia di database. Jalankan perintah
            <code class="font-mono">regions:import</code> untuk mengisi kode wilayah Kemendagri / SATUSEHAT.
        </p>

        <p
            v-if="fetchError"
            role="alert"
            class="rounded-lg border border-red-300 bg-red-50 px-3.5 py-2.5 text-xs font-medium text-red-800"
        >
            {{ fetchError }}
        </p>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-2">
            <div>
                <label for="province_code" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Provinsi <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <select
                    id="province_code"
                    ref="provinceSelect"
                    v-model="provinceCode"
                    name="province_code"
                    required
                    :aria-invalid="Boolean(errors.province_code)"
                    :aria-describedby="errors.province_code ? 'province-code-error' : undefined"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="errors.province_code ? 'border-red-600' : 'border-zinc-400'"
                    @change="onProvinceChange"
                >
                    <option value="" disabled>Pilih provinsi...</option>
                    <option v-for="item in provinces" :key="item.code" :value="item.code">
                        {{ item.name }}
                    </option>
                </select>
                <p
                    v-if="errors.province_code"
                    id="province-code-error"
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
                    <span>{{ errors.province_code }}</span>
                </p>
            </div>

            <div>
                <label for="city_code" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Kabupaten / Kota <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <div
                    v-if="loadingCities"
                    role="status"
                    class="flex min-h-12 w-full items-center justify-between gap-3 rounded-lg border border-zinc-200 bg-zinc-50 px-3.5"
                >
                    <AppSkeleton class="h-4 w-3/5" />
                    <AppSkeleton class="size-4 shrink-0 rounded-sm" />
                    <span class="sr-only">Memuat daftar kabupaten/kota...</span>
                </div>
                <select
                    v-else
                    id="city_code"
                    ref="citySelect"
                    v-model="cityCode"
                    name="city_code"
                    required
                    :disabled="!provinceCode"
                    :aria-invalid="Boolean(errors.city_code)"
                    :aria-describedby="errors.city_code ? 'city-code-error' : undefined"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 disabled:cursor-not-allowed disabled:bg-zinc-100 disabled:text-zinc-500"
                    :class="errors.city_code ? 'border-red-600' : 'border-zinc-400'"
                    @change="onCityChange"
                >
                    <option value="" disabled>Pilih kabupaten/kota...</option>
                    <option v-for="item in cities" :key="item.code" :value="item.code">
                        {{ item.name }}
                    </option>
                </select>
                <p
                    v-if="errors.city_code"
                    id="city-code-error"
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
                    <span>{{ errors.city_code }}</span>
                </p>
            </div>

            <div>
                <label for="district_code" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Kecamatan <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <div
                    v-if="loadingDistricts"
                    role="status"
                    class="flex min-h-12 w-full items-center justify-between gap-3 rounded-lg border border-zinc-200 bg-zinc-50 px-3.5"
                >
                    <AppSkeleton class="h-4 w-3/5" />
                    <AppSkeleton class="size-4 shrink-0 rounded-sm" />
                    <span class="sr-only">Memuat daftar kecamatan...</span>
                </div>
                <select
                    v-else
                    id="district_code"
                    ref="districtSelect"
                    v-model="districtCode"
                    name="district_code"
                    required
                    :disabled="!cityCode"
                    :aria-invalid="Boolean(errors.district_code)"
                    :aria-describedby="errors.district_code ? 'district-code-error' : undefined"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 disabled:cursor-not-allowed disabled:bg-zinc-100 disabled:text-zinc-500"
                    :class="errors.district_code ? 'border-red-600' : 'border-zinc-400'"
                    @change="onDistrictChange"
                >
                    <option value="" disabled>Pilih kecamatan...</option>
                    <option v-for="item in districts" :key="item.code" :value="item.code">
                        {{ item.name }}
                    </option>
                </select>
                <p
                    v-if="errors.district_code"
                    id="district-code-error"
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
                    <span>{{ errors.district_code }}</span>
                </p>
            </div>

            <div>
                <label for="village_code" class="mb-1.5 block text-sm font-medium text-zinc-900">
                    Kelurahan / Desa <span aria-hidden="true" class="text-red-600">*</span>
                </label>
                <div
                    v-if="loadingVillages"
                    role="status"
                    class="flex min-h-12 w-full items-center justify-between gap-3 rounded-lg border border-zinc-200 bg-zinc-50 px-3.5"
                >
                    <AppSkeleton class="h-4 w-3/5" />
                    <AppSkeleton class="size-4 shrink-0 rounded-sm" />
                    <span class="sr-only">Memuat daftar kelurahan/desa...</span>
                </div>
                <select
                    v-else
                    id="village_code"
                    ref="villageSelect"
                    v-model="villageCode"
                    name="village_code"
                    required
                    :disabled="!districtCode"
                    :aria-invalid="Boolean(errors.village_code)"
                    :aria-describedby="errors.village_code ? 'village-code-error' : undefined"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 disabled:cursor-not-allowed disabled:bg-zinc-100 disabled:text-zinc-500"
                    :class="errors.village_code ? 'border-red-600' : 'border-zinc-400'"
                    @change="onVillageChange"
                >
                    <option value="" disabled>Pilih kelurahan/desa...</option>
                    <option v-for="item in villages" :key="item.code" :value="item.code">
                        {{ item.name }}
                    </option>
                </select>
                <p
                    v-if="errors.village_code"
                    id="village-code-error"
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
                    <span>{{ errors.village_code }}</span>
                </p>
            </div>
        </div>

        <div class="grid grid-cols-1 gap-5 sm:grid-cols-3">
            <div>
                <label for="postal_code" class="mb-1.5 block text-sm font-medium text-zinc-900">Kode Pos</label>
                <input
                    id="postal_code"
                    ref="postalCodeInput"
                    v-model="postalCode"
                    name="postal_code"
                    type="text"
                    inputmode="numeric"
                    autocomplete="postal-code"
                    enterkeyhint="next"
                    maxlength="5"
                    pattern="\d{5}"
                    :aria-invalid="Boolean(errors.postal_code)"
                    :aria-describedby="errors.postal_code ? 'postal-code-help postal-code-error' : 'postal-code-help'"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="errors.postal_code ? 'border-red-600' : 'border-zinc-400'"
                    placeholder="10410"
                    @input="emit('clearError', 'postal_code')"
                />
                <p id="postal-code-help" class="mt-1.5 text-xs text-zinc-600">
                    5 digit (terisi otomatis jika tersedia).
                </p>
                <p
                    v-if="errors.postal_code"
                    id="postal-code-error"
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
                    <span>{{ errors.postal_code }}</span>
                </p>
            </div>

            <div>
                <label for="rt" class="mb-1.5 block text-sm font-medium text-zinc-900">RT</label>
                <input
                    id="rt"
                    ref="rtInput"
                    v-model="rt"
                    name="rt"
                    type="text"
                    inputmode="numeric"
                    enterkeyhint="next"
                    maxlength="3"
                    :aria-invalid="Boolean(errors.rt)"
                    :aria-describedby="errors.rt ? 'rt-help rt-error' : 'rt-help'"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="errors.rt ? 'border-red-600' : 'border-zinc-400'"
                    placeholder="001"
                    @input="emit('clearError', 'rt')"
                />
                <p id="rt-help" class="mt-1.5 text-xs text-zinc-600">Opsional, format 3 digit (mis. 001).</p>
                <p
                    v-if="errors.rt"
                    id="rt-error"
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
                    <span>{{ errors.rt }}</span>
                </p>
            </div>

            <div>
                <label for="rw" class="mb-1.5 block text-sm font-medium text-zinc-900">RW</label>
                <input
                    id="rw"
                    ref="rwInput"
                    v-model="rw"
                    name="rw"
                    type="text"
                    inputmode="numeric"
                    enterkeyhint="next"
                    maxlength="3"
                    :aria-invalid="Boolean(errors.rw)"
                    :aria-describedby="errors.rw ? 'rw-help rw-error' : 'rw-help'"
                    class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="errors.rw ? 'border-red-600' : 'border-zinc-400'"
                    placeholder="004"
                    @input="emit('clearError', 'rw')"
                />
                <p id="rw-help" class="mt-1.5 text-xs text-zinc-600">Opsional, format 3 digit (mis. 004).</p>
                <p
                    v-if="errors.rw"
                    id="rw-error"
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
                    <span>{{ errors.rw }}</span>
                </p>
            </div>
        </div>

        <div
            v-if="provinceCode || cityCode || districtCode || villageCode"
            class="flex flex-wrap items-center gap-2 rounded-xl border border-zinc-200 bg-zinc-50 px-3.5 py-2.5 text-xs text-zinc-700"
        >
            <span class="font-semibold text-zinc-900">Kode SATUSEHAT:</span>
            <span class="rounded bg-white px-2 py-0.5 font-mono ring-1 ring-zinc-200">
                Prov: {{ provinceCode || '—' }}
            </span>
            <span class="rounded bg-white px-2 py-0.5 font-mono ring-1 ring-zinc-200">
                Kab/Kota: {{ cityCode || '—' }}
            </span>
            <span class="rounded bg-white px-2 py-0.5 font-mono ring-1 ring-zinc-200">
                Kec: {{ districtCode || '—' }}
            </span>
            <span class="rounded bg-white px-2 py-0.5 font-mono ring-1 ring-zinc-200">
                Kel/Desa: {{ villageCode || '—' }}
            </span>
        </div>
    </div>
</template>
