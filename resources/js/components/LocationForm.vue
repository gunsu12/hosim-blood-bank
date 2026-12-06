<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import type { Location } from '@/types';

const props = withDefaults(
    defineProps<{
        location?: Location;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        location: undefined,
    },
);

const form = useForm({
    name: props.location?.name ?? '',
    description: props.location?.description ?? '',
});

const nameInput = ref<HTMLInputElement | null>(null);
const descriptionInput = ref<HTMLTextAreaElement | null>(null);

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

function focusFirstError(errors: Record<string, string>) {
    if (errors.name) {
        nameInput.value?.focus();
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
        aria-labelledby="location-form-heading"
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

        <div>
            <label for="location-name" class="block text-sm font-medium text-zinc-800">
                Nama Lokasi <span class="text-red-600" aria-hidden="true">*</span>
            </label>
            <input
                id="location-name"
                ref="nameInput"
                v-model="form.name"
                name="name"
                type="text"
                required
                maxlength="255"
                :aria-invalid="Boolean(form.errors.name)"
                :aria-describedby="form.errors.name ? 'location-name-error' : 'location-name-hint'"
                placeholder="Contoh: Ruang Penyimpanan Utama Lantai 1"
                class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                :class="form.errors.name ? 'border-red-500 ring-1 ring-red-500' : ''"
            />
            <p id="location-name-hint" class="mt-1 text-xs text-zinc-500">
                Nama ruangan, gedung, atau area penyimpanan darah di fasilitas.
            </p>
            <p v-if="form.errors.name" id="location-name-error" class="mt-1 text-xs font-medium text-red-600">
                {{ form.errors.name }}
            </p>
        </div>

        <div>
            <label for="location-description" class="block text-sm font-medium text-zinc-800">Deskripsi</label>
            <textarea
                id="location-description"
                ref="descriptionInput"
                v-model="form.description"
                name="description"
                rows="4"
                maxlength="1000"
                :aria-invalid="Boolean(form.errors.description)"
                :aria-describedby="form.errors.description ? 'location-description-error' : 'location-description-hint'"
                placeholder="Keterangan gedung, lantai, akses ruangan, atau catatan operasional lokasi..."
                class="mt-1.5 block w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                :class="form.errors.description ? 'border-red-500 ring-1 ring-red-500' : ''"
            />
            <p id="location-description-hint" class="mt-1 text-xs text-zinc-500">Opsional. Maksimal 1.000 karakter.</p>
            <p
                v-if="form.errors.description"
                id="location-description-error"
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
            <AppButton type="submit" variant="primary" :loading="form.processing">
                {{ form.processing ? 'Menyimpan...' : submitLabel }}
            </AppButton>
        </div>
    </form>
</template>
