<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import type { ManagedUser, Role } from '@/types';

const props = withDefaults(
    defineProps<{
        targetUser?: ManagedUser;
        roles: Role[];
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
        cancelHref: string;
        canUpdateProfile?: boolean;
        canAssignRoles?: boolean;
    }>(),
    {
        targetUser: undefined,
        canUpdateProfile: true,
        canAssignRoles: true,
    },
);

const { isSuperAdmin } = useAuth();

const form = useForm({
    name: props.targetUser?.name ?? '',
    email: props.targetUser?.email ?? '',
    password: '',
    password_confirmation: '',
    role_ids: props.targetUser?.roles?.map((role) => role.id) ?? [],
});

const showPassword = ref(false);
const nameInput = ref<HTMLInputElement | null>(null);
const emailInput = ref<HTMLInputElement | null>(null);
const passwordInput = ref<HTMLInputElement | null>(null);

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

function isRoleLocked(role: Role): boolean {
    return (role.is_system || role.slug === 'super_admin') && !isSuperAdmin.value;
}

function focusFirstError(errors: Record<string, string>) {
    if (errors.name) {
        nameInput.value?.focus();
    } else if (errors.email) {
        emailInput.value?.focus();
    } else if (errors.password) {
        passwordInput.value?.focus();
    }
}

function submit() {
    const transformed = form.transform((data) => {
        if (props.method === 'post') {
            return {
                name: data.name,
                email: data.email,
                password: data.password,
                password_confirmation: data.password_confirmation,
                role_ids: props.canAssignRoles ? data.role_ids : [],
            };
        }

        const payload: Record<string, unknown> = {};
        if (props.canUpdateProfile) {
            payload.name = data.name;
            payload.email = data.email;
            if (data.password.trim() !== '') {
                payload.password = data.password;
                payload.password_confirmation = data.password_confirmation;
            }
        }
        if (props.canAssignRoles) {
            payload.role_ids = data.role_ids;
        }
        return payload;
    });

    const options = {
        preserveScroll: true,
        onError: (errors: Record<string, string>) => {
            focusFirstError(errors);
        },
    };

    if (props.method === 'put') {
        transformed.put(props.action, options);
    } else {
        transformed.post(props.action, options);
    }
}
</script>

<template>
    <form :action="action" method="post" aria-labelledby="user-form-heading" class="space-y-6" @submit.prevent="submit">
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

        <div v-if="canUpdateProfile" class="space-y-5">
            <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
                <div>
                    <label for="user-name" class="block text-sm font-medium text-zinc-800">
                        Nama Lengkap <span class="text-red-600" aria-hidden="true">*</span>
                    </label>
                    <input
                        id="user-name"
                        ref="nameInput"
                        v-model="form.name"
                        name="name"
                        type="text"
                        required
                        maxlength="255"
                        autocomplete="name"
                        :aria-invalid="Boolean(form.errors.name)"
                        :aria-describedby="form.errors.name ? 'user-name-error' : undefined"
                        placeholder="Nama lengkap petugas"
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.name ? 'border-red-500 ring-1 ring-red-500' : ''"
                    />
                    <p v-if="form.errors.name" id="user-name-error" class="mt-1 text-xs font-medium text-red-600">
                        {{ form.errors.name }}
                    </p>
                </div>

                <div>
                    <label for="user-email" class="block text-sm font-medium text-zinc-800">
                        Alamat Email <span class="text-red-600" aria-hidden="true">*</span>
                    </label>
                    <input
                        id="user-email"
                        ref="emailInput"
                        v-model="form.email"
                        name="email"
                        type="email"
                        required
                        maxlength="255"
                        autocomplete="email"
                        autocorrect="off"
                        autocapitalize="none"
                        spellcheck="false"
                        :aria-invalid="Boolean(form.errors.email)"
                        :aria-describedby="form.errors.email ? 'user-email-error' : undefined"
                        placeholder="petugas@bdrs.local"
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.email ? 'border-red-500 ring-1 ring-red-500' : ''"
                    />
                    <p v-if="form.errors.email" id="user-email-error" class="mt-1 text-xs font-medium text-red-600">
                        {{ form.errors.email }}
                    </p>
                </div>
            </div>

            <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
                <div>
                    <div class="flex items-center justify-between gap-2">
                        <label for="user-password" class="block text-sm font-medium text-zinc-800">
                            {{ method === 'post' ? 'Password' : 'Password Baru' }}
                            <span v-if="method === 'post'" class="text-red-600" aria-hidden="true">*</span>
                        </label>
                        <button
                            type="button"
                            :aria-pressed="showPassword"
                            class="text-xs font-medium text-zinc-600 underline-offset-2 hover:text-zinc-900 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            @click="showPassword = !showPassword"
                        >
                            {{ showPassword ? 'Sembunyikan' : 'Tampilkan' }}
                        </button>
                    </div>
                    <input
                        id="user-password"
                        ref="passwordInput"
                        v-model="form.password"
                        name="password"
                        :type="showPassword ? 'text' : 'password'"
                        :required="method === 'post'"
                        autocomplete="new-password"
                        :aria-invalid="Boolean(form.errors.password)"
                        :aria-describedby="form.errors.password ? 'user-password-error' : 'user-password-hint'"
                        :placeholder="
                            method === 'post' ? 'Minimal 8 karakter' : 'Kosongkan jika tidak mengubah password'
                        "
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.password ? 'border-red-500 ring-1 ring-red-500' : ''"
                    />
                    <p id="user-password-hint" class="mt-1 text-xs text-zinc-500">
                        {{
                            method === 'post'
                                ? 'Gunakan minimal 8 karakter.'
                                : 'Opsional. Isi hanya jika ingin mengganti password pengguna.'
                        }}
                    </p>
                    <p
                        v-if="form.errors.password"
                        id="user-password-error"
                        class="mt-1 text-xs font-medium text-red-600"
                    >
                        {{ form.errors.password }}
                    </p>
                </div>

                <div>
                    <label for="user-password-confirmation" class="block text-sm font-medium text-zinc-800">
                        Konfirmasi Password
                        <span
                            v-if="method === 'post' || form.password.length > 0"
                            class="text-red-600"
                            aria-hidden="true"
                            >*</span
                        >
                    </label>
                    <input
                        id="user-password-confirmation"
                        v-model="form.password_confirmation"
                        name="password_confirmation"
                        :type="showPassword ? 'text' : 'password'"
                        :required="method === 'post' || form.password.length > 0"
                        autocomplete="new-password"
                        placeholder="Ulangi password"
                        class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    />
                </div>
            </div>
        </div>

        <fieldset
            v-if="canAssignRoles"
            class="space-y-3"
            :class="canUpdateProfile ? 'border-t border-zinc-200 pt-6' : ''"
        >
            <legend class="block text-sm font-medium text-zinc-800">Pilih Role Pengguna (boleh lebih dari satu)</legend>
            <p class="text-xs text-zinc-500">
                Hak akses efektif pengguna adalah gabungan dari seluruh permission pada role yang dipilih.
            </p>

            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <div
                    v-for="role in roles"
                    :key="role.id"
                    class="flex items-start gap-3 rounded-xl border p-4 transition"
                    :class="[
                        form.role_ids.includes(role.id)
                            ? 'border-red-500 bg-red-50/40 ring-1 ring-red-500'
                            : 'border-zinc-200 bg-white hover:border-zinc-300',
                        isRoleLocked(role) ? 'opacity-60' : '',
                    ]"
                >
                    <input
                        :id="`user-role-${role.id}`"
                        v-model="form.role_ids"
                        name="role_ids[]"
                        type="checkbox"
                        :value="role.id"
                        :disabled="isRoleLocked(role)"
                        class="mt-1 size-4 shrink-0 rounded accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 disabled:cursor-not-allowed"
                    />
                    <label
                        :for="`user-role-${role.id}`"
                        class="min-w-0 flex-1"
                        :class="isRoleLocked(role) ? 'cursor-not-allowed' : 'cursor-pointer'"
                    >
                        <span class="flex flex-wrap items-center gap-2">
                            <span class="text-sm font-semibold text-zinc-900">{{ role.name }}</span>
                            <span
                                v-if="role.is_system"
                                class="rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-800 ring-1 ring-amber-200"
                            >
                                Sistem
                            </span>
                        </span>
                        <span class="mt-0.5 block font-mono text-[11px] text-zinc-500">
                            {{ role.slug }} · {{ role.permissions_count ?? 0 }} izin
                        </span>
                        <span v-if="role.description" class="mt-1 block text-xs text-zinc-600">
                            {{ role.description }}
                        </span>
                    </label>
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
