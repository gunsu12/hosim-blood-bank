<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { ManagedUser } from '@/types';

const props = defineProps<{
    target_user: ManagedUser;
    effective_permissions: string[];
}>();

const { user: currentUser, can, isSuperAdmin } = useAuth();
const deleting = ref(false);
const isLoadingPage = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

const targetIsSuperAdmin = computed(() =>
    Boolean(props.target_user.roles?.some((role) => role.slug === 'super_admin')),
);
const canEdit = computed(
    () => (can('users.update') || can('users.assign_roles')) && (!targetIsSuperAdmin.value || isSuperAdmin.value),
);
const canDelete = computed(
    () =>
        can('users.delete') &&
        currentUser.value?.id !== props.target_user.id &&
        (!targetIsSuperAdmin.value || isSuperAdmin.value),
);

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
    router.delete(`/users/${props.target_user.id}`, {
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
        if (visit.method === 'get' && visit.url.pathname.startsWith('/users')) {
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
    <Head :title="target_user.name" />

    <AppLayout :title="target_user.name" :subtitle="target_user.email">
        <div class="mx-auto max-w-5xl space-y-6">
            <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <Link
                    href="/users"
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
                    Kembali ke Daftar Pengguna
                </Link>

                <div class="flex flex-wrap items-center gap-3">
                    <Link
                        v-if="canEdit"
                        :href="`/users/${target_user.id}/edit`"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                    >
                        Ubah Pengguna
                    </Link>
                    <AppButton v-if="canDelete" type="button" variant="primary" @click="openDeleteDialog">
                        Hapus Pengguna
                    </AppButton>
                </div>
            </div>

            <div v-if="isLoadingPage" role="status" class="space-y-6">
                <span class="sr-only">Memuat halaman detail pengguna...</span>
                <section aria-hidden="true" class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <AppSkeleton class="h-5 w-44" />
                    <div class="mt-6 space-y-4">
                        <AppSkeleton class="h-4 w-2/3" />
                        <AppSkeleton class="h-4 w-1/2" />
                    </div>
                </section>
            </div>

            <template v-else>
                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Informasi Pengguna
                    </h2>
                    <dl class="mt-4 grid grid-cols-1 gap-4 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">ID Pengguna</dt>
                            <dd class="mt-0.5 font-mono text-xs text-zinc-800">#{{ target_user.id }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Nama Lengkap</dt>
                            <dd class="mt-0.5 font-medium text-zinc-900">{{ target_user.name }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Email</dt>
                            <dd class="mt-0.5 break-all text-zinc-900">{{ target_user.email }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Status Verifikasi Email</dt>
                            <dd class="mt-1">
                                <span
                                    class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                    :class="
                                        target_user.email_verified_at
                                            ? 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200'
                                            : 'bg-zinc-100 text-zinc-700 ring-1 ring-zinc-200'
                                    "
                                >
                                    {{ target_user.email_verified_at ? 'Terverifikasi' : 'Belum diverifikasi' }}
                                </span>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Terdaftar pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(target_user.created_at) }}</dd>
                        </div>
                        <div>
                            <dt class="text-xs font-medium text-zinc-500">Diperbarui pada</dt>
                            <dd class="mt-0.5 text-zinc-700">{{ formatTimestamp(target_user.updated_at) }}</dd>
                        </div>
                    </dl>
                </section>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Role yang Dimiliki ({{ target_user.roles?.length ?? 0 }})
                    </h2>
                    <p v-if="!target_user.roles || target_user.roles.length === 0" class="mt-4 text-sm text-zinc-600">
                        Pengguna ini belum memiliki role.
                    </p>
                    <div v-else class="mt-4 flex flex-wrap gap-2">
                        <template v-for="role in target_user.roles" :key="role.id">
                            <Link
                                v-if="can('roles.view')"
                                :href="`/roles/${role.id}`"
                                class="inline-flex items-center gap-2 rounded-full px-3 py-1 text-xs font-medium transition hover:opacity-85"
                                :class="
                                    role.slug === 'super_admin'
                                        ? 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'
                                        : 'bg-sky-50 text-sky-800 ring-1 ring-sky-200'
                                "
                            >
                                <span>{{ role.name }}</span>
                                <span class="font-mono text-[10px] opacity-75">({{ role.slug }})</span>
                            </Link>
                            <span
                                v-else
                                class="inline-flex items-center gap-2 rounded-full px-3 py-1 text-xs font-medium"
                                :class="
                                    role.slug === 'super_admin'
                                        ? 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'
                                        : 'bg-sky-50 text-sky-800 ring-1 ring-sky-200'
                                "
                            >
                                {{ role.name }}
                            </span>
                        </template>
                    </div>
                </section>

                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                    <h2 class="border-b border-zinc-200 pb-3 text-base font-semibold text-zinc-900">
                        Hak Akses Efektif ({{ effective_permissions.length }})
                    </h2>
                    <p v-if="effective_permissions.length === 0" class="mt-4 text-sm text-zinc-600">
                        Tidak ada hak akses aktif untuk pengguna ini.
                    </p>
                    <div v-else class="mt-4 flex flex-wrap gap-2">
                        <span
                            v-for="perm in effective_permissions"
                            :key="perm"
                            class="inline-flex items-center rounded-md bg-zinc-100 px-2.5 py-1 font-mono text-xs font-medium text-zinc-800 ring-1 ring-zinc-200"
                        >
                            {{ perm }}
                        </span>
                    </div>
                </section>
            </template>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-user-dialog-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-user-dialog-title" class="text-lg font-semibold text-zinc-900">Hapus akun pengguna?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Pengguna
                <span class="font-semibold text-zinc-900">{{ target_user.name }}</span>
                ({{ target_user.email }}) akan dihapus secara permanen dan seluruh sesinya akan diakhiri.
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
