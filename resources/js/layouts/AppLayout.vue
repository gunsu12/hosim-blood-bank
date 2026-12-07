<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, onMounted, onUnmounted, ref } from 'vue';

import { useAuth } from '@/composables/useAuth';
import type { AuthUser, SharedProps } from '@/types';

const props = defineProps<{
    user?: AuthUser;
    title: string;
    subtitle?: string;
}>();

type NavIcon =
    | 'dashboard'
    | 'building'
    | 'map-pin'
    | 'archive'
    | 'layers'
    | 'sliders'
    | 'shield'
    | 'droplet'
    | 'clipboard'
    | 'users'
    | 'flask'
    | 'truck'
    | 'chart';

interface NavItem {
    label: string;
    href?: string;
    icon: NavIcon;
    soon?: boolean;
    permission?: string;
}

interface NavGroup {
    label: string;
    items: NavItem[];
}

const navGroups: NavGroup[] = [
    {
        label: 'Utama',
        items: [{ label: 'Dashboard', href: '/dashboard', icon: 'dashboard' }],
    },
    {
        label: 'Operasional Bank Darah',
        items: [
            { label: 'Asal Darah', href: '/suppliers', icon: 'building', permission: 'suppliers.view' },
            { label: 'Lokasi', href: '/locations', icon: 'map-pin', permission: 'locations.view' },
            { label: 'Penyimpanan', href: '/storages', icon: 'archive', permission: 'storages.view' },
            { label: 'Komponen Darah', href: '/blood-components', icon: 'layers', permission: 'blood_components.view' },
            {
                label: 'Penerimaan Darah',
                href: '/blood-receipts',
                icon: 'clipboard',
                permission: 'blood_receipts.view',
            },
            { label: 'Stok Darah', href: '/blood-units', icon: 'droplet', permission: 'blood_units.view' },
            { label: 'Permintaan Darah', icon: 'clipboard', soon: true },
            { label: 'Data Pendonor', icon: 'users', soon: true },
            { label: 'Uji Silang (Crossmatch)', icon: 'flask', soon: true },
            { label: 'Distribusi', icon: 'truck', soon: true },
            { label: 'Laporan', icon: 'chart', soon: true },
        ],
    },
    {
        label: 'Pengaturan & Akses',
        items: [
            { label: 'Pengaturan Sistem', href: '/settings', icon: 'sliders', permission: 'settings.view' },
            { label: 'Role & Hak Akses', href: '/roles', icon: 'shield', permission: 'roles.view' },
            { label: 'Pengguna', href: '/users', icon: 'users', permission: 'users.view' },
        ],
    },
];

const page = usePage<SharedProps>();
const { can } = useAuth();
const currentUser = computed(() => props.user ?? page.props.auth.user);
const visibleNavGroups = computed(() =>
    navGroups
        .map((group) => ({
            ...group,
            items: group.items.filter((item) => !item.permission || can(item.permission)),
        }))
        .filter((group) => group.items.length > 0),
);
const sidebarCollapsed = ref(false);
const drawerOpen = ref(false);

const drawerRef = ref<HTMLDialogElement | null>(null);
const scrollerRef = ref<HTMLDivElement | null>(null);
const sheetRef = ref<HTMLElement | null>(null);

const userInitials = computed(() => {
    const parts = (currentUser.value?.name ?? '').trim().split(/\s+/).filter(Boolean);
    if (parts.length === 0) return 'BD';
    if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
    return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
});

function isActive(href?: string): boolean {
    if (!href) return false;
    return page.url === href || page.url.startsWith(`${href}/`) || page.url.startsWith(`${href}?`);
}

async function openDrawer() {
    const drawer = drawerRef.value;
    const scroller = scrollerRef.value;
    if (!drawer || !scroller) return;

    if (!drawer.open) {
        drawer.showModal();
    }

    if (typeof CSS !== 'undefined' && !CSS.supports('scroll-initial-target', 'nearest')) {
        scroller.scrollTo({ left: scroller.offsetWidth, behavior: 'instant' as ScrollBehavior });
        await new Promise<void>((resolve) => {
            requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
        });
    }

    scroller.scrollTo({ left: 0, behavior: 'auto' });
}

function closeDrawer() {
    const scroller = scrollerRef.value;
    if (!scroller) return;
    scroller.scrollTo({ left: scroller.offsetWidth, behavior: 'auto' });
}

let observer: IntersectionObserver | undefined;
let cleanupListeners: (() => void) | undefined;

onMounted(() => {
    const drawer = drawerRef.value;
    const scroller = scrollerRef.value;
    const sheet = sheetRef.value;
    if (!drawer || !scroller || !sheet) return;

    const visibleThreshold = 1 / Math.max(window.innerWidth, 1);

    observer = new IntersectionObserver(
        (entries) => {
            const entry = entries.at(-1);
            if (!entry) return;

            if (entry.intersectionRatio < visibleThreshold) {
                if (drawer.open) {
                    drawer.close();
                }
                drawerOpen.value = false;
            } else if (entry.intersectionRatio === 1) {
                drawerOpen.value = true;
            }
        },
        { root: drawer, threshold: [visibleThreshold, 1] },
    );
    observer.observe(sheet);

    const onDrawerClick = (event: MouseEvent) => {
        if (event.target instanceof Node && !sheet.contains(event.target)) {
            closeDrawer();
        }
    };

    const onDrawerCancel = (event: Event) => {
        if (event.cancelable) {
            event.preventDefault();
            closeDrawer();
        }
    };

    drawer.addEventListener('click', onDrawerClick);
    drawer.addEventListener('cancel', onDrawerCancel);

    let onScrollerScroll: (() => void) | undefined;
    if (typeof CSS !== 'undefined' && !CSS.supports('animation-timeline: scroll()')) {
        onScrollerScroll = () => {
            const width = sheet.offsetWidth || 1;
            const ratio = Math.max(0, Math.min(1, 1 - scroller.scrollLeft / width));
            drawer.style.setProperty('--drawer-backdrop', String(ratio));
        };
        scroller.addEventListener('scroll', onScrollerScroll, { passive: true });
    }

    cleanupListeners = () => {
        drawer.removeEventListener('click', onDrawerClick);
        drawer.removeEventListener('cancel', onDrawerCancel);
        if (onScrollerScroll) {
            scroller.removeEventListener('scroll', onScrollerScroll);
        }
    };
});

onUnmounted(() => {
    observer?.disconnect();
    cleanupListeners?.();
});
</script>

<template>
    <div class="flex min-h-screen bg-zinc-50 text-zinc-900">
        <!-- Mobile Navigation Drawer -->
        <dialog id="mobile-nav-drawer" ref="drawerRef" class="Drawer lg:hidden" aria-label="Navigasi utama">
            <div ref="scrollerRef" class="Drawer-scroller">
                <nav
                    ref="sheetRef"
                    aria-label="Menu navigasi seluler"
                    class="Drawer-sheet flex flex-col border-r border-zinc-200 bg-white text-zinc-900 shadow-xl"
                >
                    <div class="flex shrink-0 items-center justify-between border-b border-zinc-200 px-4 py-4">
                        <Link
                            href="/dashboard"
                            class="inline-flex items-center gap-2.5 text-sm font-semibold tracking-wide text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            @click="closeDrawer"
                        >
                            <span
                                class="flex size-8 items-center justify-center rounded-lg bg-red-600 text-white"
                                aria-hidden="true"
                            >
                                <svg viewBox="0 0 24 24" fill="currentColor" class="size-4">
                                    <path
                                        d="M12 2.5c-.5 0-.96.24-1.24.64C8.42 6.45 5 11.2 5 14.75a7 7 0 1 0 14 0c0-3.55-3.42-8.3-5.76-11.61A1.5 1.5 0 0 0 12 2.5Z"
                                    />
                                </svg>
                            </span>
                            <span>
                                <span class="block text-sm leading-tight font-bold text-zinc-900">Bank Darah</span>
                                <span class="block text-[11px] font-medium text-zinc-500">BDRS Panel</span>
                            </span>
                        </Link>

                        <button
                            type="button"
                            autofocus
                            aria-label="Tutup menu navigasi"
                            class="flex size-11 items-center justify-center rounded-lg text-zinc-600 transition hover:bg-zinc-100 hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            @click="closeDrawer"
                        >
                            <svg
                                aria-hidden="true"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                class="size-5"
                            >
                                <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
                            </svg>
                        </button>
                    </div>

                    <div class="min-h-0 flex-1 space-y-6 overflow-y-auto px-3 py-5">
                        <div v-for="group in visibleNavGroups" :key="group.label">
                            <p class="px-3 text-[11px] font-semibold tracking-wider text-zinc-500 uppercase">
                                {{ group.label }}
                            </p>
                            <ul class="mt-2 space-y-1">
                                <li v-for="item in group.items" :key="item.label">
                                    <Link
                                        v-if="item.href"
                                        :href="item.href"
                                        :aria-current="isActive(item.href) ? 'page' : undefined"
                                        class="group flex min-h-11 items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                        :class="
                                            isActive(item.href)
                                                ? 'border-l-2 border-red-600 bg-red-50 font-semibold text-red-700'
                                                : 'text-zinc-700 hover:bg-zinc-100 hover:text-zinc-900'
                                        "
                                        @click="closeDrawer"
                                    >
                                        <svg
                                            v-if="item.icon === 'dashboard'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6ZM3.75 15.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25ZM13.5 6a2.25 2.25 0 0 1 2.25-2.25H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6ZM13.5 15.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25A2.25 2.25 0 0 1 13.5 18v-2.25Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'map-pin'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M15 10.5a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z"
                                            />
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M19.5 10.5c0 7.142-7.5 11.25-7.5 11.25S4.5 17.642 4.5 10.5a7.5 7.5 0 1 1 15 0Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'archive'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="m20.25 7.5-.625 10.632a2.25 2.25 0 0 1-2.247 2.118H6.622a2.25 2.25 0 0 1-2.247-2.118L3.75 7.5M10 11.25h4M3.375 7.5h17.25c.621 0 1.125-.504 1.125-1.125v-1.5c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'layers'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M6.429 9.75 2.25 12l4.179 2.25m0-4.5 5.571 3 5.571-3m-11.142 0L2.25 7.5 12 2.25l9.75 5.25-4.179 2.25m0 0L21.75 12l-4.179 2.25m0 0 4.179 2.25L12 21.75 2.25 16.5l4.179-2.25m11.142 0-5.571 3-5.571-3"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'sliders'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M10.5 6h9.75M10.5 6a1.5 1.5 0 1 1-3 0m3 0a1.5 1.5 0 1 0-3 0M3.75 6H7.5m3 12h9.75m-9.75 0a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m-3.75 0H7.5m9-6h3.75m-3.75 0a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m-9.75 0h9.75"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'droplet'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M12 3.25c-2.8 3.9-6 8.05-6 11.25a6 6 0 1 0 12 0c0-3.2-3.2-7.35-6-11.25Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'clipboard'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M9 12h6m-6 4h6m2 5H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5.586a1 1 0 0 1 .707.293l5.414 5.414a1 1 0 0 1 .293.707V19a2 2 0 0 1-2 2Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'shield'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M9 12.75 11.25 15 15 9.75m-3-7.036A11.959 11.959 0 0 1 3.598 6 11.99 11.99 0 0 0 3 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else-if="item.icon === 'users'"
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M15 19.128a9.38 9.38 0 0 0 2.625.372 9.337 9.337 0 0 0 4.121-.952 4.125 4.125 0 0 0-7.533-2.493M15 19.128v-.003c0-1.113-.285-2.16-.786-3.07M15 19.128v.106A12.318 12.318 0 0 1 8.624 21c-2.331 0-4.512-.645-6.374-1.766l-.001-.109a6.375 6.375 0 0 1 11.964-3.07M12 6.375a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0Zm8.25 2.25a2.625 2.625 0 1 1-5.25 0 2.625 2.625 0 0 1 5.25 0Z"
                                            />
                                        </svg>
                                        <svg
                                            v-else
                                            aria-hidden="true"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="1.8"
                                            class="size-5 shrink-0"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M3.75 21h16.5M4.5 3h15M5.25 3v18m13.5-18v18M9 6.75h1.5m-1.5 3h1.5m-1.5 3h1.5m3-6H15m-1.5 3H15m-1.5 3H15M9 21v-3.375c0-.621.504-1.125 1.125-1.125h3.75c.621 0 1.125.504 1.125 1.125V21"
                                            />
                                        </svg>
                                        <span class="truncate">{{ item.label }}</span>
                                    </Link>
                                    <span
                                        v-else
                                        aria-disabled="true"
                                        class="flex min-h-11 cursor-not-allowed items-center justify-between gap-3 rounded-lg px-3 py-2 text-sm text-zinc-500"
                                    >
                                        <span class="flex min-w-0 items-center gap-3">
                                            <svg
                                                v-if="item.icon === 'droplet'"
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M12 3.25c-2.8 3.9-6 8.05-6 11.25a6 6 0 1 0 12 0c0-3.2-3.2-7.35-6-11.25Z"
                                                />
                                            </svg>
                                            <svg
                                                v-else-if="item.icon === 'clipboard'"
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M9 12h6m-6 4h6m2 5H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5.586a1 1 0 0 1 .707.293l5.414 5.414a1 1 0 0 1 .293.707V19a2 2 0 0 1-2 2Z"
                                                />
                                            </svg>
                                            <svg
                                                v-else-if="item.icon === 'users'"
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M15 19.128a9.38 9.38 0 0 0 2.625.372 9.337 9.337 0 0 0 4.121-.952 4.125 4.125 0 0 0-7.533-2.493M15 19.128v-.003c0-1.113-.285-2.16-.786-3.07M15 19.128v.106A12.318 12.318 0 0 1 8.624 21c-2.331 0-4.512-.645-6.374-1.766l-.001-.109a6.375 6.375 0 0 1 11.964-3.07M12 6.375a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0Zm8.25 2.25a2.625 2.625 0 1 1-5.25 0 2.625 2.625 0 0 1 5.25 0Z"
                                                />
                                            </svg>
                                            <svg
                                                v-else-if="item.icon === 'flask'"
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M9.75 3.104v5.714a2.25 2.25 0 0 1-.659 1.591L5 14.5M9.75 3.104c-.251.023-.501.05-.75.082m.75-.082a24.301 24.301 0 0 1 4.5 0m0 0v5.714c0 .597.237 1.17.659 1.591L19.8 15.3M14.25 3.104c.251.023.501.05.75.082M19.8 15.3l-1.57.393A9.065 9.065 0 0 1 12 15a9.065 9.065 0 0 0-6.23-.693L5 14.5m14.8.8 1.402 1.402c1.232 1.232.65 3.318-1.067 3.611A48.309 48.309 0 0 1 12 21c-2.773 0-5.491-.235-8.135-.687-1.718-.293-2.3-2.379-1.067-3.61L5 14.5"
                                                />
                                            </svg>
                                            <svg
                                                v-else-if="item.icon === 'truck'"
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M8.25 18.75a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m3 0h6m-9 0H3.375a1.125 1.125 0 0 1-1.125-1.125V14.25m17.25 4.5a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m3 0h1.125c.621 0 1.129-.504 1.09-1.124a17.902 17.902 0 0 0-3.213-9.193 2.056 2.056 0 0 0-1.58-.86H14.25M16.5 18.75h-2.25m0-11.177v-.958c0-.568-.422-1.048-.987-1.106a48.554 48.554 0 0 0-10.026 0 1.106 1.106 0 0 0-.987 1.106v7.635m12-6.677v6.677m0 4.5v-4.5m0 0h-12"
                                                />
                                            </svg>
                                            <svg
                                                v-else
                                                aria-hidden="true"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="1.8"
                                                class="size-5 shrink-0"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M3 13.125C3 12.504 3.504 12 4.125 12h2.25c.621 0 1.125.504 1.125 1.125v6.75C7.5 20.496 6.996 21 6.375 21h-2.25A1.125 1.125 0 0 1 3 19.875v-6.75ZM9.75 8.625c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125v11.25c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 0 1-1.125-1.125V8.625ZM16.5 4.125c0-.621.504-1.125 1.125-1.125h2.25C20.496 3 21 3.504 21 4.125v15.75c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 0 1-1.125-1.125V4.125Z"
                                                />
                                            </svg>
                                            <span class="truncate">{{ item.label }}</span>
                                        </span>
                                        <span
                                            v-if="item.soon"
                                            class="shrink-0 rounded-full bg-zinc-100 px-2 py-0.5 text-[10px] font-medium text-zinc-600"
                                        >
                                            Segera
                                        </span>
                                    </span>
                                </li>
                            </ul>
                        </div>
                    </div>

                    <div
                        class="mt-auto shrink-0 border-t border-zinc-200 bg-white p-4 pb-[max(1rem,env(safe-area-inset-bottom))]"
                    >
                        <div class="flex items-center gap-3">
                            <span
                                class="flex size-9 shrink-0 items-center justify-center rounded-full bg-red-100 text-xs font-semibold text-red-700"
                                aria-hidden="true"
                            >
                                {{ userInitials }}
                            </span>
                            <div class="min-w-0 flex-1">
                                <p class="truncate text-sm font-medium text-zinc-900">{{ currentUser?.name }}</p>
                                <p class="truncate text-xs text-zinc-600">{{ currentUser?.email }}</p>
                            </div>
                        </div>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            class="mt-3 flex min-h-11 w-full items-center justify-center gap-2 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        >
                            Keluar
                        </Link>
                    </div>
                </nav>
            </div>
        </dialog>

        <!-- Desktop Collapsible Side Panel -->
        <aside
            class="sticky top-0 hidden h-dvh shrink-0 flex-col border-r border-zinc-200 bg-white transition-[width] duration-200 lg:flex"
            :class="sidebarCollapsed ? 'w-20' : 'w-64'"
            aria-label="Panel samping navigasi"
        >
            <div
                class="flex h-16 shrink-0 items-center border-b border-zinc-200 px-4"
                :class="sidebarCollapsed ? 'justify-center' : 'justify-between'"
            >
                <Link
                    href="/dashboard"
                    class="inline-flex items-center gap-2.5 overflow-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    :title="sidebarCollapsed ? 'Bank Darah' : undefined"
                >
                    <span
                        class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-red-600 text-white"
                        aria-hidden="true"
                    >
                        <svg viewBox="0 0 24 24" fill="currentColor" class="size-4">
                            <path
                                d="M12 2.5c-.5 0-.96.24-1.24.64C8.42 6.45 5 11.2 5 14.75a7 7 0 1 0 14 0c0-3.55-3.42-8.3-5.76-11.61A1.5 1.5 0 0 0 12 2.5Z"
                            />
                        </svg>
                    </span>
                    <span v-if="!sidebarCollapsed" class="min-w-0">
                        <span class="block truncate text-sm leading-tight font-bold text-zinc-900">Bank Darah</span>
                        <span class="block truncate text-[11px] font-medium text-zinc-500">BDRS Panel</span>
                    </span>
                </Link>

                <button
                    v-if="!sidebarCollapsed"
                    type="button"
                    :aria-expanded="!sidebarCollapsed"
                    aria-label="Ciutkan panel samping"
                    class="flex size-9 items-center justify-center rounded-lg text-zinc-600 transition hover:bg-zinc-100 hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    @click="sidebarCollapsed = true"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-5"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="M15.75 19.5 8.25 12l7.5-7.5" />
                    </svg>
                </button>
            </div>

            <div v-if="sidebarCollapsed" class="flex shrink-0 justify-center border-b border-zinc-200 py-2">
                <button
                    type="button"
                    :aria-expanded="!sidebarCollapsed"
                    aria-label="Perluas panel samping"
                    title="Perluas panel samping"
                    class="flex size-10 items-center justify-center rounded-lg text-zinc-600 transition hover:bg-zinc-100 hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    @click="sidebarCollapsed = false"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-5"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="m8.25 4.5 7.5 7.5-7.5 7.5" />
                    </svg>
                </button>
            </div>

            <nav aria-label="Navigasi utama" class="min-h-0 flex-1 space-y-6 overflow-y-auto px-3 py-5">
                <div v-for="group in visibleNavGroups" :key="group.label">
                    <p
                        v-if="!sidebarCollapsed"
                        class="px-3 text-[11px] font-semibold tracking-wider text-zinc-500 uppercase"
                    >
                        {{ group.label }}
                    </p>
                    <ul class="space-y-1" :class="sidebarCollapsed ? '' : 'mt-2'">
                        <li v-for="item in group.items" :key="item.label">
                            <Link
                                v-if="item.href"
                                :href="item.href"
                                :title="sidebarCollapsed ? item.label : undefined"
                                :aria-label="sidebarCollapsed ? item.label : undefined"
                                :aria-current="isActive(item.href) ? 'page' : undefined"
                                class="flex min-h-11 items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                :class="[
                                    sidebarCollapsed ? 'justify-center' : '',
                                    isActive(item.href)
                                        ? 'border-l-2 border-red-600 bg-red-50 font-semibold text-red-700'
                                        : 'text-zinc-700 hover:bg-zinc-100 hover:text-zinc-900',
                                ]"
                            >
                                <svg
                                    v-if="item.icon === 'dashboard'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6ZM3.75 15.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25ZM13.5 6a2.25 2.25 0 0 1 2.25-2.25H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6ZM13.5 15.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25A2.25 2.25 0 0 1 13.5 18v-2.25Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'map-pin'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M15 10.5a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z"
                                    />
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M19.5 10.5c0 7.142-7.5 11.25-7.5 11.25S4.5 17.642 4.5 10.5a7.5 7.5 0 1 1 15 0Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'archive'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="m20.25 7.5-.625 10.632a2.25 2.25 0 0 1-2.247 2.118H6.622a2.25 2.25 0 0 1-2.247-2.118L3.75 7.5M10 11.25h4M3.375 7.5h17.25c.621 0 1.125-.504 1.125-1.125v-1.5c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'layers'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M6.429 9.75 2.25 12l4.179 2.25m0-4.5 5.571 3 5.571-3m-11.142 0L2.25 7.5 12 2.25l9.75 5.25-4.179 2.25m0 0L21.75 12l-4.179 2.25m0 0 4.179 2.25L12 21.75 2.25 16.5l4.179-2.25m11.142 0-5.571 3-5.571-3"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'sliders'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M10.5 6h9.75M10.5 6a1.5 1.5 0 1 1-3 0m3 0a1.5 1.5 0 1 0-3 0M3.75 6H7.5m3 12h9.75m-9.75 0a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m-3.75 0H7.5m9-6h3.75m-3.75 0a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m-9.75 0h9.75"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'droplet'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M12 3.25c-2.8 3.9-6 8.05-6 11.25a6 6 0 1 0 12 0c0-3.2-3.2-7.35-6-11.25Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'clipboard'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M9 12h6m-6 4h6m2 5H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5.586a1 1 0 0 1 .707.293l5.414 5.414a1 1 0 0 1 .293.707V19a2 2 0 0 1-2 2Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'shield'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M9 12.75 11.25 15 15 9.75m-3-7.036A11.959 11.959 0 0 1 3.598 6 11.99 11.99 0 0 0 3 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285Z"
                                    />
                                </svg>
                                <svg
                                    v-else-if="item.icon === 'users'"
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M15 19.128a9.38 9.38 0 0 0 2.625.372 9.337 9.337 0 0 0 4.121-.952 4.125 4.125 0 0 0-7.533-2.493M15 19.128v-.003c0-1.113-.285-2.16-.786-3.07M15 19.128v.106A12.318 12.318 0 0 1 8.624 21c-2.331 0-4.512-.645-6.374-1.766l-.001-.109a6.375 6.375 0 0 1 11.964-3.07M12 6.375a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0Zm8.25 2.25a2.625 2.625 0 1 1-5.25 0 2.625 2.625 0 0 1 5.25 0Z"
                                    />
                                </svg>
                                <svg
                                    v-else
                                    aria-hidden="true"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    class="size-5 shrink-0"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        d="M3.75 21h16.5M4.5 3h15M5.25 3v18m13.5-18v18M9 6.75h1.5m-1.5 3h1.5m-1.5 3h1.5m3-6H15m-1.5 3H15m-1.5 3H15M9 21v-3.375c0-.621.504-1.125 1.125-1.125h3.75c.621 0 1.125.504 1.125 1.125V21"
                                    />
                                </svg>
                                <span v-if="!sidebarCollapsed" class="truncate">{{ item.label }}</span>
                            </Link>
                            <span
                                v-else
                                aria-disabled="true"
                                :title="sidebarCollapsed ? `${item.label} (Segera)` : undefined"
                                class="flex min-h-11 cursor-not-allowed items-center gap-3 rounded-lg px-3 py-2 text-sm text-zinc-500"
                                :class="sidebarCollapsed ? 'justify-center' : 'justify-between'"
                            >
                                <span class="flex min-w-0 items-center gap-3">
                                    <svg
                                        v-if="item.icon === 'droplet'"
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M12 3.25c-2.8 3.9-6 8.05-6 11.25a6 6 0 1 0 12 0c0-3.2-3.2-7.35-6-11.25Z"
                                        />
                                    </svg>
                                    <svg
                                        v-else-if="item.icon === 'clipboard'"
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M9 12h6m-6 4h6m2 5H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5.586a1 1 0 0 1 .707.293l5.414 5.414a1 1 0 0 1 .293.707V19a2 2 0 0 1-2 2Z"
                                        />
                                    </svg>
                                    <svg
                                        v-else-if="item.icon === 'users'"
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M15 19.128a9.38 9.38 0 0 0 2.625.372 9.337 9.337 0 0 0 4.121-.952 4.125 4.125 0 0 0-7.533-2.493M15 19.128v-.003c0-1.113-.285-2.16-.786-3.07M15 19.128v.106A12.318 12.318 0 0 1 8.624 21c-2.331 0-4.512-.645-6.374-1.766l-.001-.109a6.375 6.375 0 0 1 11.964-3.07M12 6.375a3.375 3.375 0 1 1-6.75 0 3.375 3.375 0 0 1 6.75 0Zm8.25 2.25a2.625 2.625 0 1 1-5.25 0 2.625 2.625 0 0 1 5.25 0Z"
                                        />
                                    </svg>
                                    <svg
                                        v-else-if="item.icon === 'flask'"
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M9.75 3.104v5.714a2.25 2.25 0 0 1-.659 1.591L5 14.5M9.75 3.104c-.251.023-.501.05-.75.082m.75-.082a24.301 24.301 0 0 1 4.5 0m0 0v5.714c0 .597.237 1.17.659 1.591L19.8 15.3M14.25 3.104c.251.023.501.05.75.082M19.8 15.3l-1.57.393A9.065 9.065 0 0 1 12 15a9.065 9.065 0 0 0-6.23-.693L5 14.5m14.8.8 1.402 1.402c1.232 1.232.65 3.318-1.067 3.611A48.309 48.309 0 0 1 12 21c-2.773 0-5.491-.235-8.135-.687-1.718-.293-2.3-2.379-1.067-3.61L5 14.5"
                                        />
                                    </svg>
                                    <svg
                                        v-else-if="item.icon === 'truck'"
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M8.25 18.75a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m3 0h6m-9 0H3.375a1.125 1.125 0 0 1-1.125-1.125V14.25m17.25 4.5a1.5 1.5 0 0 1-3 0m3 0a1.5 1.5 0 0 0-3 0m3 0h1.125c.621 0 1.129-.504 1.09-1.124a17.902 17.902 0 0 0-3.213-9.193 2.056 2.056 0 0 0-1.58-.86H14.25M16.5 18.75h-2.25m0-11.177v-.958c0-.568-.422-1.048-.987-1.106a48.554 48.554 0 0 0-10.026 0 1.106 1.106 0 0 0-.987 1.106v7.635m12-6.677v6.677m0 4.5v-4.5m0 0h-12"
                                        />
                                    </svg>
                                    <svg
                                        v-else
                                        aria-hidden="true"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="1.8"
                                        class="size-5 shrink-0"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M3 13.125C3 12.504 3.504 12 4.125 12h2.25c.621 0 1.125.504 1.125 1.125v6.75C7.5 20.496 6.996 21 6.375 21h-2.25A1.125 1.125 0 0 1 3 19.875v-6.75ZM9.75 8.625c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125v11.25c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 0 1-1.125-1.125V8.625ZM16.5 4.125c0-.621.504-1.125 1.125-1.125h2.25C20.496 3 21 3.504 21 4.125v15.75c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 0 1-1.125-1.125V4.125Z"
                                        />
                                    </svg>
                                    <span v-if="!sidebarCollapsed" class="truncate">{{ item.label }}</span>
                                </span>
                                <span
                                    v-if="!sidebarCollapsed && item.soon"
                                    class="shrink-0 rounded-full bg-zinc-100 px-2 py-0.5 text-[10px] font-medium text-zinc-600"
                                >
                                    Segera
                                </span>
                            </span>
                        </li>
                    </ul>
                </div>
            </nav>

            <div class="mt-auto shrink-0 border-t border-zinc-200 bg-white p-3">
                <div class="flex items-center gap-3 px-1" :class="sidebarCollapsed ? 'justify-center' : ''">
                    <span
                        class="flex size-9 shrink-0 items-center justify-center rounded-full bg-red-100 text-xs font-semibold text-red-700"
                        :title="
                            sidebarCollapsed && currentUser ? `${currentUser.name} (${currentUser.email})` : undefined
                        "
                        aria-hidden="true"
                    >
                        {{ userInitials }}
                    </span>
                    <div v-if="!sidebarCollapsed" class="min-w-0 flex-1">
                        <p class="truncate text-sm font-medium text-zinc-900">{{ currentUser?.name }}</p>
                        <p class="truncate text-xs text-zinc-600">{{ currentUser?.email }}</p>
                    </div>
                </div>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    :title="sidebarCollapsed ? 'Keluar' : undefined"
                    :aria-label="sidebarCollapsed ? 'Keluar' : undefined"
                    class="mt-3 flex min-h-10 w-full items-center justify-center gap-2 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.8"
                        class="size-4 shrink-0"
                    >
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M15.75 9V5.25A2.25 2.25 0 0 0 13.5 3h-6a2.25 2.25 0 0 0-2.25 2.25v13.5A2.25 2.25 0 0 0 7.5 21h6a2.25 2.25 0 0 0 2.25-2.25V15m3 0 3-3m0 0-3-3m3 3H9"
                        />
                    </svg>
                    <span v-if="!sidebarCollapsed">Keluar</span>
                </Link>
            </div>
        </aside>

        <!-- Main Shell -->
        <div class="flex min-w-0 flex-1 flex-col">
            <header class="sticky top-0 z-20 border-b border-zinc-200 bg-white/95 backdrop-blur">
                <div class="flex h-16 items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
                    <div class="flex min-w-0 items-center gap-3">
                        <button
                            type="button"
                            aria-label="Buka menu navigasi"
                            :aria-expanded="drawerOpen"
                            aria-controls="mobile-nav-drawer"
                            class="flex size-11 shrink-0 items-center justify-center rounded-lg border border-zinc-300 bg-white text-zinc-700 transition hover:bg-zinc-100 hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 lg:hidden"
                            @click="openDrawer"
                        >
                            <svg
                                aria-hidden="true"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                                class="size-5"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"
                                />
                            </svg>
                        </button>

                        <div class="min-w-0">
                            <h1 class="truncate text-lg font-semibold tracking-tight text-zinc-900 sm:text-xl">
                                {{ title }}
                            </h1>
                            <p v-if="subtitle" class="hidden truncate text-xs text-zinc-600 sm:block">
                                {{ subtitle }}
                            </p>
                        </div>
                    </div>

                    <div class="flex shrink-0 items-center gap-3">
                        <div
                            class="hidden items-center gap-2 rounded-full border border-zinc-200 bg-zinc-50 py-1 pr-3 pl-1.5 sm:flex"
                        >
                            <span
                                class="flex size-7 items-center justify-center rounded-full bg-red-100 text-xs font-semibold text-red-700"
                                aria-hidden="true"
                            >
                                {{ userInitials }}
                            </span>
                            <span class="max-w-40 truncate text-sm font-medium text-zinc-800">{{
                                currentUser?.name
                            }}</span>
                        </div>
                    </div>
                </div>
            </header>

            <main class="flex-1 p-4 sm:p-6 lg:p-8">
                <div
                    v-if="typeof page.flash?.toast === 'string'"
                    role="status"
                    aria-live="polite"
                    class="mx-auto mb-6 max-w-6xl rounded-xl border border-emerald-300 bg-emerald-50 px-4 py-3 text-sm font-medium text-emerald-900 shadow-xs"
                >
                    {{ page.flash.toast }}
                </div>
                <div
                    v-if="typeof page.flash?.error === 'string'"
                    role="alert"
                    aria-live="assertive"
                    class="mx-auto mb-6 max-w-6xl rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm font-medium text-red-900 shadow-xs"
                >
                    {{ page.flash.error }}
                </div>
                <slot />
            </main>
        </div>
    </div>
</template>
