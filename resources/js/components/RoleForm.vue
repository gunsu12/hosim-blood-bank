<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import type { Permission, Role } from '@/types';

const props = withDefaults(
    defineProps<{
        role?: Role;
        permissions: Permission[];
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
    }>(),
    {
        role: undefined,
    },
);

const MODULE_LABELS: Record<string, string> = {
    suppliers: 'Asal Darah',
    locations: 'Lokasi',
    storages: 'Penyimpanan',
    blood_components: 'Komponen Darah',
    blood_receipts: 'Penerimaan Darah',
    blood_units: 'Stok Darah',
    settings: 'Pengaturan Sistem',
    roles: 'Role & Hak Akses',
    users: 'Manajemen Pengguna',
};

const MODULE_ORDER = [
    'suppliers',
    'locations',
    'storages',
    'blood_components',
    'blood_receipts',
    'blood_units',
    'settings',
    'roles',
    'users',
];

const form = useForm({
    name: props.role?.name ?? '',
    slug: props.role?.slug ?? '',
    description: props.role?.description ?? '',
    permission_ids: props.role?.permissions?.map((permission) => permission.id) ?? [],
});

const slugTouched = ref(Boolean(props.role));
const nameInput = ref<HTMLInputElement | null>(null);
const slugInput = ref<HTMLInputElement | null>(null);
const descriptionInput = ref<HTMLTextAreaElement | null>(null);

const isSystemRole = computed(() => Boolean(props.role?.is_system));
const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

const permissionGroups = computed(() => {
    const grouped = new Map<string, Permission[]>();

    for (const permission of props.permissions) {
        const list = grouped.get(permission.module) ?? [];
        list.push(permission);
        grouped.set(permission.module, list);
    }

    return Array.from(grouped.entries())
        .sort(([a], [b]) => {
            const indexA = MODULE_ORDER.indexOf(a);
            const indexB = MODULE_ORDER.indexOf(b);
            if (indexA !== -1 && indexB !== -1) return indexA - indexB;
            if (indexA !== -1) return -1;
            if (indexB !== -1) return 1;
            return a.localeCompare(b);
        })
        .map(([moduleKey, items]) => ({
            moduleKey,
            label: MODULE_LABELS[moduleKey] ?? moduleKey,
            items,
        }));
});

function toSlug(value: string): string {
    return value
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '_')
        .replace(/^_+|_+$/g, '');
}

watch(
    () => form.name,
    (value) => {
        if (props.method === 'post' && !slugTouched.value) {
            form.slug = toSlug(value);
        }
    },
);

function selectGroup(items: Permission[], select: boolean) {
    const groupIds = items.map((item) => item.id);
    if (select) {
        const merged = new Set([...form.permission_ids, ...groupIds]);
        form.permission_ids = Array.from(merged);
    } else {
        const removeSet = new Set(groupIds);
        form.permission_ids = form.permission_ids.filter((id) => !removeSet.has(id));
    }
}

function isGroupFullySelected(items: Permission[]): boolean {
    return items.length > 0 && items.every((item) => form.permission_ids.includes(item.id));
}

function focusFirstError(errors: Record<string, string>) {
    if (errors.name) {
        nameInput.value?.focus();
    } else if (errors.slug) {
        slugInput.value?.focus();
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
    <form :action="action" method="post" aria-labelledby="role-form-heading" class="space-y-6" @submit.prevent="submit">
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

        <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
            <div>
                <label for="role-name" class="block text-sm font-medium text-zinc-800">
                    Nama Role <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="role-name"
                    ref="nameInput"
                    v-model="form.name"
                    name="name"
                    type="text"
                    required
                    maxlength="100"
                    :aria-invalid="Boolean(form.errors.name)"
                    :aria-describedby="form.errors.name ? 'role-name-error' : 'role-name-hint'"
                    placeholder="Contoh: Kepala Ruangan BDRS"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="form.errors.name ? 'border-red-500 ring-1 ring-red-500' : ''"
                />
                <p id="role-name-hint" class="mt-1 text-xs text-zinc-500">
                    Nama tampilan role untuk kelompok pengguna ini.
                </p>
                <p v-if="form.errors.name" id="role-name-error" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.name }}
                </p>
            </div>

            <div>
                <label for="role-slug" class="block text-sm font-medium text-zinc-800">
                    Slug Role <span class="text-red-600" aria-hidden="true">*</span>
                </label>
                <input
                    id="role-slug"
                    ref="slugInput"
                    v-model="form.slug"
                    name="slug"
                    type="text"
                    required
                    maxlength="100"
                    pattern="[a-z0-9_]+"
                    autocapitalize="none"
                    autocorrect="off"
                    spellcheck="false"
                    :readonly="isSystemRole"
                    :aria-invalid="Boolean(form.errors.slug)"
                    :aria-describedby="form.errors.slug ? 'role-slug-error' : 'role-slug-hint'"
                    placeholder="contoh: kepala_ruangan"
                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 px-3.5 py-2.5 font-mono text-sm text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :class="[
                        isSystemRole ? 'cursor-not-allowed bg-zinc-100 text-zinc-600' : 'bg-white',
                        form.errors.slug ? 'border-red-500 ring-1 ring-red-500' : '',
                    ]"
                    @input="slugTouched = true"
                />
                <p id="role-slug-hint" class="mt-1 text-xs text-zinc-500">
                    {{
                        isSystemRole
                            ? 'Slug role bawaan sistem terkunci dan tidak dapat diubah.'
                            : 'Hanya huruf kecil, angka, dan underscore (a-z, 0-9, _).'
                    }}
                </p>
                <p v-if="form.errors.slug" id="role-slug-error" class="mt-1 text-xs font-medium text-red-600">
                    {{ form.errors.slug }}
                </p>
            </div>
        </div>

        <div>
            <label for="role-description" class="block text-sm font-medium text-zinc-800">Deskripsi</label>
            <textarea
                id="role-description"
                ref="descriptionInput"
                v-model="form.description"
                name="description"
                rows="3"
                maxlength="500"
                :aria-invalid="Boolean(form.errors.description)"
                :aria-describedby="form.errors.description ? 'role-description-error' : 'role-description-hint'"
                placeholder="Ringkasan tanggung jawab atau cakupan akses untuk role ini..."
                class="mt-1.5 block w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                :class="form.errors.description ? 'border-red-500 ring-1 ring-red-500' : ''"
            />
            <p id="role-description-hint" class="mt-1 text-xs text-zinc-500">Opsional. Maksimal 500 karakter.</p>
            <p v-if="form.errors.description" id="role-description-error" class="mt-1 text-xs font-medium text-red-600">
                {{ form.errors.description }}
            </p>
        </div>

        <div class="space-y-4 border-t border-zinc-200 pt-6">
            <div class="flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                <div>
                    <h3 class="text-sm font-semibold text-zinc-900">Matriks Hak Akses (Permissions)</h3>
                    <p class="text-xs text-zinc-600">
                        Dipilih: <span class="font-semibold text-zinc-900">{{ form.permission_ids.length }}</span> dari
                        {{ permissions.length }} hak akses.
                    </p>
                </div>
            </div>

            <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
                <fieldset
                    v-for="group in permissionGroups"
                    :key="group.moduleKey"
                    class="rounded-xl border border-zinc-200 bg-zinc-50/50 p-4"
                >
                    <legend class="px-1 text-sm font-semibold text-zinc-900">{{ group.label }}</legend>
                    <div class="mb-3 flex items-center justify-between border-b border-zinc-200 pb-2">
                        <span class="font-mono text-[11px] text-zinc-500 uppercase">{{ group.moduleKey }}</span>
                        <button
                            type="button"
                            class="text-xs font-medium text-sky-700 underline-offset-2 hover:text-sky-800 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-700"
                            @click="selectGroup(group.items, !isGroupFullySelected(group.items))"
                        >
                            {{ isGroupFullySelected(group.items) ? 'Bersihkan' : 'Pilih Semua' }}
                        </button>
                    </div>

                    <ul class="space-y-2.5">
                        <li
                            v-for="permission in group.items"
                            :key="permission.id"
                            class="flex items-start gap-3 rounded-lg border border-zinc-200 bg-white p-3 transition hover:border-zinc-300"
                        >
                            <input
                                :id="`perm-${permission.id}`"
                                v-model="form.permission_ids"
                                name="permission_ids[]"
                                type="checkbox"
                                :value="permission.id"
                                class="mt-0.5 size-4 shrink-0 rounded accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            />
                            <label :for="`perm-${permission.id}`" class="min-w-0 flex-1 cursor-pointer">
                                <span class="flex flex-wrap items-center gap-2">
                                    <span class="text-sm font-medium text-zinc-900">{{ permission.name }}</span>
                                    <span class="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] text-zinc-600">
                                        {{ permission.slug }}
                                    </span>
                                </span>
                                <span v-if="permission.description" class="mt-0.5 block text-xs text-zinc-500">
                                    {{ permission.description }}
                                </span>
                            </label>
                        </li>
                    </ul>
                </fieldset>
            </div>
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
