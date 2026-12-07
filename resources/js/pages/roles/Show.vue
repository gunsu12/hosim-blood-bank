<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { Permission, Role } from '@/types';

const props = defineProps<{
    role: Role;
}>();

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

const { can, isSuperAdmin } = useAuth();
const deleting = ref(false);
const isLoadingPage = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const canEdit = computed(() => (props.role.is_system ? isSuperAdmin.value : can('roles.update')));
const canDelete = computed(() => !props.role.is_system && can('roles.delete'));

const groupedPermissions = computed(() => {
    const grouped = new Map<string, Permission[]>();
    for (const permission of props.role.permissions ?? []) {
        const list = grouped.get(permission.module) ?? [];
        list.push(permission);
        grouped.set(permission.module, list);
    }

    return Array.from(grouped.entries()).map(([moduleKey, items]) => ({
        moduleKey,
        label: MODULE_LABELS[moduleKey] ?? moduleKey,
        items,
    }));
});

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', {
        dateStyle: 'medium',
        timeStyle: 'short',
    });
}

function openDeleteDialog() {
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    if (deleting.value) return;

    deleting.value = true;
    router.delete(`/roles/${props.role.id}`, {
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close('deleted');
        },
    });
}

let cleanupDialogListeners: (() => void) | undefined;
let removeStartListener: (() => void) | undefined;
let removeFinishListener: (() => void) | undefined;

onMounted(() => {
    removeStartListener = router.on('start', (event) => {
        const visit = event.detail.visit;
        if (visit.method === 'get' && visit.url.pathname.startsWith('/roles')) {
            isLoadingPage.value = true;
        }
    });

    removeFinishListener = router.on('finish', () => {
        isLoadingPage.value = false;
    });

    const dialog = deleteDialogRef.value;
    if (!dialog) return;

    const onClose = () => {
        dialog.returnValue = '';
    };

    dialog.addEventListener('close', onClose);

    let cleanupPointer: (() => void) | undefined;
    if (!('closedBy' in HTMLDialogElement.prototype)) {
        const isOutside = (event: PointerEvent) => {
            const rect = dialog.getBoundingClientRect();
            return (
                event.clientX < rect.left ||
                event.clientX > rect.right ||
                event.clientY < rect.top ||
                event.clientY > rect.bottom
            );
        };

        let pressedOutside = false;
        const onPointerDown = (event: PointerEvent) => {
            pressedOutside = isOutside(event);
        };
        const onPointerUp = (event: PointerEvent) => {
            if (pressedOutside && isOutside(event)) {
                dialog.close();
            }
        };

        dialog.addEventListener('pointerdown', onPointerDown);
        dialog.addEventListener('pointerup', onPointerUp);
        cleanupPointer = () => {
            dialog.removeEventListener('pointerdown', onPointerDown);
            dialog.removeEventListener('pointerup', onPointerUp);
        };
    }

    cleanupDialogListeners = () => {
        dialog.removeEventListener('close', onClose);
        cleanupPointer?.();
    };
});

onUnmounted(() => {
    removeStartListener?.();
    removeFinishListener?.();
    cleanupDialogListeners?.();
});
</script>

<template>
    <Head :title="role.name" />

    <AppLayout :title="role.name" :subtitle="`Slug: ${role.slug}`">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/roles"
                    class="inline-flex w-fit items-center gap-1.5 text-sm font-medium text-zinc-600 transition hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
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
                    Kembali ke Daftar Role
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="canEdit"
                        :href="`/roles/${role.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                    >
                        Ubah Role
                    </Link>
                    <AppButton v-if="canDelete" type="button" variant="primary" @click="openDeleteDialog">
                        Hapus Role
                    </AppButton>
                </div>
            </div>

            <div v-if="isLoadingPage" role="status" class="space-y-6">
                <span class="sr-only">Memuat halaman detail role...</span>
                <section aria-hidden="true" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <AppSkeleton class="h-5 w-44" />
                    <div class="mt-6 space-y-4">
                        <AppSkeleton class="h-4 w-2/3" />
                        <AppSkeleton class="h-4 w-full" />
                    </div>
                </section>
            </div>

            <template v-else>
                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-200 pb-3">
                        <h2 class="text-base font-semibold text-zinc-900">Informasi Role</h2>
                        <span
                            v-if="role.is_system"
                            class="inline-flex items-center rounded-full bg-amber-50 px-2.5 py-0.5 text-xs font-medium text-amber-800 ring-1 ring-amber-200"
                        >
                            Role Sistem
                        </span>
                    </div>
                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">UUID Role</dt>
                            <dd class="mt-0.5 break-all font-mono text-xs text-zinc-800">{{ role.id }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Slug</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-900">{{ role.slug }}</dd>
                        </div>
                        <div class="sm:col-span-2">
                            <dt class="text-xs font-medium text-zinc-500">Deskripsi</dt>
                            <dd class="mt-0.5 whitespace-pre-line text-zinc-900">
                                {{ role.description ?? '—' }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Dibuat pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(role.created_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(role.updated_at) }}</dd>
                        </div>
                    </dl>
                </section>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Hak Akses ({{ role.permissions?.length ?? 0 }})
                    </h2>
                    <p v-if="groupedPermissions.length === 0" class="mt-4 text-sm text-zinc-600">
                        Role ini belum memiliki hak akses yang dipilih.
                    </p>
                    <div v-else class="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
                        <div
                            v-for="group in groupedPermissions"
                            :key="group.moduleKey"
                            class="rounded-xl border border-zinc-200 bg-zinc-50/50 p-4"
                        >
                            <h3 class="text-sm font-semibold text-zinc-900">{{ group.label }}</h3>
                            <ul class="mt-2.5 space-y-1.5">
                                <li
                                    v-for="permission in group.items"
                                    :key="permission.id"
                                    class="flex flex-wrap items-center justify-between gap-2 text-xs text-zinc-700"
                                >
                                    <span class="font-medium text-zinc-800">{{ permission.name }}</span>
                                    <span
                                        class="rounded bg-white px-1.5 py-0.5 font-mono text-[11px] text-zinc-600 ring-1 ring-zinc-200"
                                    >
                                        {{ permission.slug }}
                                    </span>
                                </li>
                            </ul>
                        </div>
                    </div>
                </section>

                <section v-if="can('users.view')" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-200 pb-3">
                        <h2 class="text-base font-semibold text-zinc-900">
                            Pengguna dengan Role Ini ({{ role.users?.length ?? 0 }})
                        </h2>
                        <Link
                            v-if="can('users.view')"
                            :href="`/users?role_id=${role.id}`"
                            class="text-xs font-medium text-sky-700 underline underline-offset-2 hover:text-sky-800"
                        >
                            Kelola Pengguna
                        </Link>
                    </div>
                    <p v-if="!role.users || role.users.length === 0" class="mt-4 text-sm text-zinc-600">
                        Belum ada pengguna yang terhubung ke role ini.
                    </p>
                    <ul v-else class="mt-4 divide-y divide-zinc-200">
                        <li
                            v-for="assignedUser in role.users"
                            :key="assignedUser.id"
                            class="flex flex-wrap items-center justify-between gap-2 py-2.5 text-sm"
                        >
                            <div>
                                <p class="font-medium text-zinc-900">{{ assignedUser.name }}</p>
                                <p class="text-xs text-zinc-600">{{ assignedUser.email }}</p>
                            </div>
                            <Link
                                v-if="can('users.assign_roles')"
                                :href="`/users/${assignedUser.id}/edit`"
                                class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100"
                            >
                                Atur Role
                            </Link>
                        </li>
                    </ul>
                </section>
            </template>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-role-dialog-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-role-dialog-title" class="text-lg font-semibold text-zinc-900">Hapus role?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Role
                <span class="font-semibold text-zinc-900">{{ role.name }}</span>
                akan dihapus secara permanen. Role yang masih digunakan oleh pengguna tidak dapat dihapus.
            </p>
            <form method="dialog" class="mt-6 flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                <button
                    type="submit"
                    value="cancel"
                    autofocus
                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                >
                    Batal
                </button>
                <AppButton type="button" variant="primary" :loading="deleting" @click="confirmDelete">
                    {{ deleting ? 'Menghapus...' : 'Ya, Hapus' }}
                </AppButton>
            </form>
        </dialog>
    </AppLayout>
</template>
