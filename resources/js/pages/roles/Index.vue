<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { onMounted, onUnmounted, ref, watch } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppSkeleton from '@/components/AppSkeleton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { Paginated, Role, RoleFilters } from '@/types';

const props = defineProps<{
    roles: Paginated<Role>;
    filters: RoleFilters;
}>();

const { can, isSuperAdmin } = useAuth();
const searchQuery = ref(props.filters.search ?? '');
const isLoadingList = ref(false);
const pendingDelete = ref<Role | null>(null);
const deleting = ref(false);
const deleteDialogRef = ref<HTMLDialogElement | null>(null);

watch(
    () => props.filters.search,
    (value) => {
        searchQuery.value = value ?? '';
    },
);

function submitSearch() {
    const trimmed = searchQuery.value.trim();
    router.get('/roles', trimmed ? { search: trimmed } : {}, {
        preserveState: true,
        replace: true,
    });
}

function canEditRole(role: Role): boolean {
    return role.is_system ? isSuperAdmin.value : can('roles.update');
}

function canDeleteRole(role: Role): boolean {
    return !role.is_system && can('roles.delete');
}

function formatPaginationLabel(label: string): string {
    if (label.includes('Previous')) return 'Sebelumnya';
    if (label.includes('Next')) return 'Berikutnya';
    return label;
}

function openDeleteDialog(role: Role) {
    pendingDelete.value = role;
    const dialog = deleteDialogRef.value;
    if (dialog && !dialog.open) {
        dialog.showModal();
    }
}

function confirmDelete() {
    const target = pendingDelete.value;
    if (!target || deleting.value) return;

    deleting.value = true;
    router.delete(`/roles/${target.id}`, {
        preserveScroll: true,
        onFinish: () => {
            deleting.value = false;
            deleteDialogRef.value?.close('deleted');
            pendingDelete.value = null;
        },
    });
}

let cleanupDialogListeners: (() => void) | undefined;
let removeStartListener: (() => void) | undefined;
let removeFinishListener: (() => void) | undefined;

onMounted(() => {
    removeStartListener = router.on('start', (event) => {
        const visit = event.detail.visit;
        if (visit.method === 'get' && visit.url.pathname === '/roles') {
            isLoadingList.value = true;
        }
    });

    removeFinishListener = router.on('finish', () => {
        isLoadingList.value = false;
    });

    const dialog = deleteDialogRef.value;
    if (!dialog) return;

    const onClose = () => {
        dialog.returnValue = '';
        if (!deleting.value) {
            pendingDelete.value = null;
        }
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
    <Head title="Role &amp; Hak Akses" />

    <AppLayout title="Role & Hak Akses" subtitle="Kelola role pengguna beserta matriks izin per modul">
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                    <search class="flex-1">
                        <form
                            action="/roles"
                            method="get"
                            class="flex flex-col gap-3 sm:flex-row sm:items-center"
                            @submit.prevent="submitSearch"
                        >
                            <label for="role-search" class="sr-only">Cari role</label>
                            <input
                                id="role-search"
                                v-model="searchQuery"
                                name="search"
                                type="search"
                                spellcheck="false"
                                autocapitalize="none"
                                autocorrect="off"
                                enterkeyhint="search"
                                maxlength="100"
                                placeholder="Cari nama, slug, atau deskripsi role..."
                                class="block min-h-11 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 sm:max-w-md"
                            />
                            <div class="flex items-center gap-2">
                                <AppButton type="submit" variant="secondary" :loading="isLoadingList">Cari</AppButton>
                                <Link
                                    v-if="filters.search"
                                    href="/roles"
                                    class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3.5 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                >
                                    Reset
                                </Link>
                            </div>
                        </form>
                    </search>

                    <Link
                        v-if="can('roles.create')"
                        href="/roles/create"
                        class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 hover:shadow-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4">
                            <path
                                d="M10.75 4.75a.75.75 0 0 0-1.5 0v4.5h-4.5a.75.75 0 0 0 0 1.5h4.5v4.5a.75.75 0 0 0 1.5 0v-4.5h4.5a.75.75 0 0 0 0-1.5h-4.5v-4.5Z"
                            />
                        </svg>
                        Tambah Role
                    </Link>
                </div>
            </section>

            <section class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs sm:p-6">
                <div class="mb-4 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                    <h2 id="roles-table-caption" class="text-base font-semibold text-zinc-900">Daftar Role</h2>
                    <p class="text-xs font-medium text-zinc-500">
                        Menampilkan {{ roles.from ?? 0 }}–{{ roles.to ?? 0 }} dari {{ roles.total }} role
                    </p>
                </div>

                <div
                    v-if="!isLoadingList && roles.data.length === 0"
                    class="rounded-xl border border-dashed border-zinc-300 bg-zinc-50/70 px-6 py-12 text-center"
                >
                    <p class="text-sm font-medium text-zinc-800">
                        {{
                            filters.search
                                ? `Tidak ada role yang cocok dengan "${filters.search}".`
                                : 'Belum ada role yang tercatat.'
                        }}
                    </p>
                    <div class="mt-5 flex justify-center gap-3">
                        <Link
                            v-if="filters.search"
                            href="/roles"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                        >
                            Tampilkan Semua
                        </Link>
                        <Link
                            v-if="can('roles.create')"
                            href="/roles/create"
                            class="inline-flex min-h-11 items-center justify-center rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                        >
                            Tambah Role
                        </Link>
                    </div>
                </div>

                <div
                    v-else
                    tabindex="0"
                    role="region"
                    aria-labelledby="roles-table-caption"
                    class="table-wrapper focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <span v-if="isLoadingList" role="status" class="sr-only">Memuat daftar role...</span>
                    <table class="w-full min-w-[42rem] border-collapse text-left text-sm">
                        <thead
                            class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                        >
                            <tr>
                                <th scope="col" class="px-4 py-3">Nama Role</th>
                                <th scope="col" class="px-4 py-3">Hak Akses</th>
                                <th scope="col" class="px-4 py-3">Pengguna</th>
                                <th scope="col" class="px-4 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody v-if="isLoadingList" aria-hidden="true" class="divide-y divide-zinc-200">
                            <tr v-for="rowIndex in 4" :key="`skeleton-${rowIndex}`">
                                <th scope="row" class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-4 w-40" />
                                    <AppSkeleton class="mt-2 h-3 w-56" />
                                </th>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-6 w-20 rounded-full" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <AppSkeleton class="h-6 w-20 rounded-full" />
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex justify-end gap-2">
                                        <AppSkeleton class="h-9 w-14 rounded-lg" />
                                        <AppSkeleton class="h-9 w-12 rounded-lg" />
                                    </div>
                                </td>
                            </tr>
                        </tbody>
                        <tbody v-else class="divide-y divide-zinc-200">
                            <tr v-for="role in roles.data" :key="role.id" class="hover:bg-zinc-50/70">
                                <th scope="row" class="px-4 py-3.5 align-top font-semibold text-zinc-900">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <Link
                                            :href="`/roles/${role.id}`"
                                            class="text-zinc-900 underline-offset-4 hover:text-red-700 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                        >
                                            {{ role.name }}
                                        </Link>
                                        <span
                                            class="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] font-normal text-zinc-600"
                                        >
                                            {{ role.slug }}
                                        </span>
                                        <span
                                            v-if="role.is_system"
                                            class="inline-flex items-center rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-800 ring-1 ring-amber-200"
                                        >
                                            Sistem
                                        </span>
                                    </div>
                                    <p
                                        v-if="role.description"
                                        class="mt-1 line-clamp-2 max-w-md text-xs font-normal text-zinc-600"
                                    >
                                        {{ role.description }}
                                    </p>
                                </th>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center rounded-full bg-sky-50 px-2.5 py-0.5 text-xs font-medium text-sky-800 ring-1 ring-sky-200"
                                    >
                                        {{ role.permissions_count ?? 0 }} izin
                                    </span>
                                </td>
                                <td class="px-4 py-3.5 align-top text-zinc-700">
                                    <span
                                        class="inline-flex items-center rounded-full bg-zinc-100 px-2.5 py-0.5 text-xs font-medium text-zinc-800 ring-1 ring-zinc-200"
                                    >
                                        {{ role.users_count ?? 0 }} pengguna
                                    </span>
                                </td>
                                <td class="px-4 py-3.5 align-top">
                                    <div class="flex flex-wrap items-center justify-end gap-2">
                                        <Link
                                            :href="`/roles/${role.id}`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-zinc-300 bg-white px-3 py-1.5 text-xs font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-700"
                                        >
                                            Detail
                                        </Link>
                                        <Link
                                            v-if="canEditRole(role)"
                                            :href="`/roles/${role.id}/edit`"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-sky-200 bg-sky-50 px-3 py-1.5 text-xs font-medium text-sky-800 transition hover:bg-sky-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-700"
                                        >
                                            Ubah
                                        </Link>
                                        <button
                                            v-if="canDeleteRole(role)"
                                            type="button"
                                            class="inline-flex min-h-9 items-center justify-center rounded-lg border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 transition hover:bg-red-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-700"
                                            @click="openDeleteDialog(role)"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <nav
                    v-if="roles.last_page > 1"
                    aria-label="Navigasi halaman data role"
                    class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-4"
                >
                    <p class="text-xs text-zinc-600">Halaman {{ roles.current_page }} dari {{ roles.last_page }}</p>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <template v-for="(link, index) in roles.links" :key="index">
                            <Link
                                v-if="link.url"
                                :href="link.url"
                                :aria-current="link.active ? 'page' : undefined"
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg px-3 py-1.5 text-xs font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                :class="
                                    link.active
                                        ? 'bg-red-600 text-white'
                                        : 'border border-zinc-300 bg-white text-zinc-800 hover:bg-zinc-100'
                                "
                            >
                                {{ formatPaginationLabel(link.label) }}
                            </Link>
                            <span
                                v-else
                                class="inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-1.5 text-xs text-zinc-400"
                            >
                                {{ formatPaginationLabel(link.label) }}
                            </span>
                        </template>
                    </div>
                </nav>
            </section>
        </div>

        <dialog
            ref="deleteDialogRef"
            aria-labelledby="delete-role-title"
            closedby="any"
            class="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-2xl border border-zinc-200 bg-white p-6 text-zinc-900 shadow-xl"
        >
            <h1 id="delete-role-title" class="text-lg font-semibold text-zinc-900">Hapus role?</h1>
            <p class="mt-2 text-sm text-zinc-600">
                Role
                <span class="font-semibold text-zinc-900">{{ pendingDelete?.name }}</span>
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
