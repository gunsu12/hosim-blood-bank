<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { STORAGE_TYPE_OPTIONS } from '@/lib/storageTypes';
import type { LocationOption, Storage, StorageType } from '@/types';

const props = withDefaults(
    defineProps<{
        storage?: Storage;
        locations: LocationOption[];
        defaultLocationId?: string | null;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        storage: undefined,
        defaultLocationId: null,
    },
);

const initialLocationId = props.storage?.location_id ?? props.defaultLocationId ?? '';

const form = useForm<{
    name: string;
    location_id: string;
    type: StorageType;
    description: string;
}>({
    name: props.storage?.name ?? '',
    location_id: initialLocationId,
    type: props.storage?.type ?? 'chiller',
    description: props.storage?.description ?? '',
});

const nameInput = ref<HTMLInputElement | null>(null);
const locationSelect = ref<HTMLSelectElement | null>(null);
const firstTypeRadio = ref<HTMLInputElement | null>(null);
const descriptionInput = ref<HTMLTextAreaElement | null>(null);

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

function focusFirstError(errors: Record<string, string>) {
    if (errors.name) {
        nameInput.value?.focus();
    } else if (errors.location_id) {
        locationSelect.value?.focus();
    } else if (errors.type) {
        firstTypeRadio.value?.focus();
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
        aria-labelledby="storage-form-heading"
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

        <div
            v-if="locations.length === 0"
            role="status"
            class="rounded-xl border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-950"
        >
            <p class="font-medium">Belum ada data lokasi tersedia.</p>
            <p class="mt-1 text-xs">
                Setiap unit penyimpanan harus tertaut ke suatu lokasi.
                <Link href="/locations/create" class="font-semibold underline underline-offset-2 hover:text-amber-800">
                    Tambah lokasi terlebih dahulu
                </Link>
                sebelum menyimpan unit penyimpanan.
            </p>
        </div>

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
            <div>
                <label for="storage-name" class="block text-sm font-medium text-zinc-800">
                    Nama Unit Penyimpanan <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="storage-name"
                    ref="nameInput"
                    v-model="form.name"
                    name="name"
                    type="text"
                    required
                    maxlength="255"
                    :aria-invalid="Boolean(form.errors.name)"
                    :aria-describedby="form.errors.name ? 'storage-name-error' : 'storage-name-hint'"
                    placeholder="Contoh: Blood Bank Chiller 01"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.name ? 'border-red-500 ring-1 ring-red-500' : ''"
                />
                <p id="storage-name-hint" class="mt-1 text-xs text-zinc-500">
                    Kode atau nama unik unit penyimpanan darah.
                </p>
                <p v-if="form.errors.name" id="storage-name-error" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.name }}
                </p>
            </div>

            <div>
                <label for="storage-location" class="block text-sm font-medium text-zinc-800">
                    Lokasi Penempatan <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <select
                    id="storage-location"
                    ref="locationSelect"
                    v-model="form.location_id"
                    name="location_id"
                    required
                    :aria-invalid="Boolean(form.errors.location_id)"
                    :aria-describedby="form.errors.location_id ? 'storage-location-error' : 'storage-location-hint'"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.location_id ? 'border-red-500 ring-1 ring-red-500' : ''"
                >
                    <option value="" disabled>Pilih lokasi penempatan</option>
                    <option v-for="location in locations" :key="location.id" :value="location.id">
                        {{ location.name }}
                    </option>
                </select>
                <p id="storage-location-hint" class="mt-1 text-xs text-zinc-500">
                    Ruangan atau area tempat unit ini ditempatkan.
                </p>
                <p
                    v-if="form.errors.location_id"
                    id="storage-location-error"
                    class="mt-1 text-xs font-medium text-red-600"
                >
                    {{ form.errors.location_id }}
                </p>
            </div>
        </div>

        <fieldset
            :aria-invalid="Boolean(form.errors.type)"
            :aria-describedby="form.errors.type ? 'storage-type-error' : undefined"
            class="space-y-3"
        >
            <legend class="block text-sm font-medium text-zinc-800">
                Tipe Penyimpanan <span class="text-red-600" aria-hidden="true">*</span>
            </legend>

            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <div
                    v-for="(option, index) in STORAGE_TYPE_OPTIONS"
                    :key="option.value"
                    class="relative flex min-h-16 items-start gap-3 rounded-xl border p-3.5 transition"
                    :class="
                        form.type === option.value
                            ? 'border-red-500 bg-red-50/50 ring-1 ring-red-500'
                            : 'border-zinc-200 bg-white hover:border-zinc-300 hover:bg-zinc-50/60'
                    "
                >
                    <input
                        :id="`storage-type-${option.value}`"
                        :ref="
                            (el) => {
                                if (index === 0) firstTypeRadio = el as HTMLInputElement | null;
                            }
                        "
                        v-model="form.type"
                        name="type"
                        type="radio"
                        :value="option.value"
                        required
                        class="mt-1 size-4 shrink-0 accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    />
                    <label :for="`storage-type-${option.value}`" class="min-w-0 flex-1 cursor-pointer">
                        <span class="block text-sm font-semibold text-zinc-900">{{ option.label }}</span>
                        <span class="mt-0.5 block text-xs text-zinc-600">{{ option.hint }}</span>
                    </label>
                </div>
            </div>

            <p v-if="form.errors.type" id="storage-type-error" class="text-xs font-medium text-red-600">
                {{ form.errors.type }}
            </p>
        </fieldset>

        <div>
            <label for="storage-description" class="block text-sm font-medium text-zinc-800">Deskripsi</label>
            <textarea
                id="storage-description"
                ref="descriptionInput"
                v-model="form.description"
                name="description"
                rows="4"
                maxlength="1000"
                :aria-invalid="Boolean(form.errors.description)"
                :aria-describedby="form.errors.description ? 'storage-description-error' : 'storage-description-hint'"
                placeholder="Kapasitas rak, merek/seri alat, kisaran suhu operasional, atau catatan pemeliharaan..."
                class="mt-1.5 block w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                :class="form.errors.description ? 'border-red-500 ring-1 ring-red-500' : ''"
            />
            <p id="storage-description-hint" class="mt-1 text-xs text-zinc-500">Opsional. Maksimal 1.000 karakter.</p>
            <p
                v-if="form.errors.description"
                id="storage-description-error"
                class="mt-1 text-xs font-medium text-red-600"
            >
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
            <AppButton type="submit" variant="primary" :loading="form.processing" :disabled="locations.length === 0">
                {{ form.processing ? 'Menyimpan...' : submitLabel }}
            </AppButton>
        </div>
    </form>
</template>
