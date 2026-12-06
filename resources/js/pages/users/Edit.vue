<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import UserForm from '@/components/UserForm.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { ManagedUser, Role } from '@/types';

const props = defineProps<{
    target_user: ManagedUser;
    roles: Role[];
}>();

const { can, isSuperAdmin } = useAuth();

const targetIsSuperAdmin = computed(() =>
    Boolean(props.target_user.roles?.some((role) => role.slug === 'super_admin')),
);
const canUpdateProfile = computed(() => can('users.update') && (!targetIsSuperAdmin.value || isSuperAdmin.value));
const canAssignRoles = computed(() => can('users.assign_roles') && (!targetIsSuperAdmin.value || isSuperAdmin.value));
</script>

<template>
    <Head :title="`Ubah ${target_user.name}`" />

    <AppLayout title="Ubah Pengguna" :subtitle="`${target_user.name} (${target_user.email})`">
        <div class="mx-auto max-w-4xl space-y-6">
            <div>
                <Link
                    :href="`/users/${target_user.id}`"
                    class="inline-flex items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-4"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M12.5 15 7.5 10l5-5" />
                    </svg>
                    Kembali ke Detail Pengguna
                </Link>
            </div>

            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div class="mb-6 border-b border-zinc-200 pb-4">
                    <h2 id="user-form-heading" class="text-lg font-semibold text-zinc-900">
                        Perbarui Data &amp; Role Pengguna
                    </h2>
                    <p class="mt-1 text-sm text-zinc-600">
                        ID: <span class="font-mono text-xs text-zinc-800">#{{ target_user.id }}</span>
                    </p>
                </div>

                <UserForm
                    :target-user="target_user"
                    :roles="roles"
                    :action="`/users/${target_user.id}`"
                    method="put"
                    submit-label="Simpan Perubahan"
                    :cancel-href="`/users/${target_user.id}`"
                    :can-update-profile="canUpdateProfile"
                    :can-assign-roles="canAssignRoles"
                />
            </section>
        </div>
    </AppLayout>
</template>
