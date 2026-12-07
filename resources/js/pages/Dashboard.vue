<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import AppLayout from '@/layouts/AppLayout.vue';
import { getBloodUnitStatusMeta, MOVEMENT_ACTION_LABELS } from '@/lib/bloodStock';
import type {
    AuthUser,
    BloodGroupStockItem,
    ComponentStockItem,
    DashboardKpis,
    PriorityAlertItem,
    RecentMovementItem,
} from '@/types';

const props = defineProps<{
    user: AuthUser;
    can_view_stock: boolean;
    can_view_receipts: boolean;
    kpis: DashboardKpis | null;
    blood_group_stock: BloodGroupStockItem[];
    component_stock: ComponentStockItem[];
    priority_alerts: PriorityAlertItem[];
    recent_movements: RecentMovementItem[];
}>();

const kpiCards = computed(() => {
    if (!props.kpis) return [];

    return [
        {
            label: 'Stok Available',
            value: `${props.kpis.total_available} kantong`,
            note: `${props.kpis.critical_blood_groups_count} golongan kritis (< ${props.kpis.min_stock_threshold})`,
            href: '/blood-units?status=available',
        },
        {
            label: 'Jatuh Tempo Retur PMI',
            value: `${props.kpis.return_due_soon_count} kantong`,
            note: `Rentang H-${props.kpis.return_due_warning_days} atau lewat tenggat`,
            href: '/blood-units?alert=return_due',
        },
        {
            label: 'Mendekati Kedaluwarsa',
            value: `${props.kpis.near_expiry_count} kantong`,
            note: `Dalam ${props.kpis.expiry_warning_days} hari ke depan`,
            href: '/blood-units?alert=near_expiry',
        },
        {
            label: 'Menunggu Verifikasi',
            value: `${props.kpis.pending_verification_units} kantong`,
            note: props.can_view_receipts
                ? `${props.kpis.pending_receipts} dokumen penerimaan draft`
                : 'Kantong berstatus karantina',
            href: props.can_view_receipts ? '/blood-receipts?status=draft' : '/blood-units?status=quarantined',
        },
    ];
});

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    const date = new Date(`${raw}T00:00:00`);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleDateString('id-ID', { dateStyle: 'medium' });
}

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
}

function alertBadge(kind: PriorityAlertItem['alert_kind']) {
    if (kind === 'return_overdue') return { label: 'Retur Lewat Tenggat', cls: 'bg-red-100 text-red-900' };
    if (kind === 'return_due') return { label: 'Jadwal Retur PMI', cls: 'bg-indigo-50 text-indigo-800' };
    if (kind === 'expired') return { label: 'Kedaluwarsa', cls: 'bg-red-100 text-red-900' };
    return { label: 'Mendekati Kedaluwarsa', cls: 'bg-amber-50 text-amber-800' };
}
</script>

<template>
    <Head title="Dashboard" />

    <AppLayout :user="user" title="Dashboard" subtitle="Ringkasan operasional Bank Darah Rumah Sakit">
        <div class="mx-auto max-w-6xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                    <div>
                        <p class="text-xs font-semibold tracking-wider text-red-700 uppercase">
                            Bank Darah Rumah Sakit
                        </p>
                        <h2 class="mt-1 text-xl font-semibold tracking-tight text-zinc-900 sm:text-2xl">
                            Selamat datang, {{ user.name }}
                        </h2>
                        <p class="mt-1 text-sm text-zinc-600">
                            Anda masuk menggunakan akun
                            <span class="font-medium text-zinc-900">{{ user.email }}</span>.
                        </p>
                    </div>
                    <span
                        class="inline-flex w-fit items-center gap-2 rounded-full border border-emerald-200 bg-emerald-50 px-3 py-1.5 text-xs font-medium text-emerald-800"
                    >
                        <span class="size-2 rounded-full bg-emerald-600" aria-hidden="true" />
                        Sistem Aktif
                    </span>
                </div>
            </section>

            <template v-if="can_view_stock && kpis">
                <section
                    aria-label="Ringkasan metrik utama"
                    class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4"
                >
                    <Link
                        v-for="card in kpiCards"
                        :key="card.label"
                        :href="card.href"
                        class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs transition hover:border-red-300"
                    >
                        <p class="text-xs font-medium text-zinc-600">{{ card.label }}</p>
                        <p class="mt-2 text-2xl font-semibold tracking-tight text-zinc-900">{{ card.value }}</p>
                        <p class="mt-1 text-xs text-zinc-500">{{ card.note }}</p>
                    </Link>
                </section>

                <section
                    aria-labelledby="blood-stock-heading"
                    class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs"
                >
                    <div class="flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                        <div>
                            <h2 id="blood-stock-heading" class="text-base font-semibold text-zinc-900">
                                Stok Available per Golongan Darah (ABO &amp; Rhesus)
                            </h2>
                            <p class="text-xs text-zinc-600">
                                Ambang stok kritis saat ini: &lt; {{ kpis.min_stock_threshold }} kantong per golongan.
                            </p>
                        </div>
                        <Link href="/blood-units" class="text-xs font-semibold text-red-700 hover:underline">
                            Lihat Semua Kantong &rarr;
                        </Link>
                    </div>

                    <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-4">
                        <Link
                            v-for="item in blood_group_stock"
                            :key="item.label"
                            :href="`/blood-units?status=available&abo_group=${item.abo_group}&rhesus=${item.rhesus}`"
                            class="rounded-xl border border-zinc-200 bg-zinc-50/70 p-4 transition hover:border-red-300"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <span
                                    class="inline-flex min-w-10 items-center justify-center rounded-lg bg-red-100 px-2.5 py-1 text-sm font-bold text-red-700"
                                >
                                    {{ item.label }}
                                </span>
                                <span
                                    class="rounded-full px-2 py-0.5 text-[11px] font-medium"
                                    :class="
                                        item.status === 'safe'
                                            ? 'bg-emerald-50 text-emerald-800'
                                            : item.status === 'critical'
                                              ? 'bg-amber-100 text-amber-900'
                                              : 'bg-zinc-200 text-zinc-700'
                                    "
                                >
                                    {{
                                        item.status === 'safe'
                                            ? 'Aman'
                                            : item.status === 'critical'
                                              ? 'Kritis'
                                              : 'Kosong'
                                    }}
                                </span>
                            </div>
                            <p class="mt-3 text-lg font-semibold text-zinc-900">{{ item.count }} kantong</p>
                        </Link>
                    </div>

                    <div v-if="component_stock.length > 0" class="mt-6 border-t border-zinc-200 pt-5">
                        <h3 class="text-xs font-semibold tracking-wider text-zinc-500 uppercase">
                            Ringkasan per Komponen Darah
                        </h3>
                        <div class="mt-3 flex flex-wrap gap-2.5">
                            <Link
                                v-for="comp in component_stock"
                                :key="comp.id"
                                :href="`/blood-units?status=available&blood_component_id=${comp.id}`"
                                class="inline-flex items-center gap-2 rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs hover:border-red-300"
                            >
                                <span class="font-mono font-bold text-red-700">{{ comp.code }}</span>
                                <span class="font-semibold text-zinc-900">{{ comp.count }} kantong</span>
                            </Link>
                        </div>
                    </div>
                </section>

                <div class="grid grid-cols-1 gap-6 xl:grid-cols-2">
                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <div class="mb-4 flex items-center justify-between">
                            <h2 class="text-base font-semibold text-zinc-900">
                                Prioritas Retur PMI &amp; Mendekati Kedaluwarsa
                            </h2>
                            <Link
                                href="/blood-units?alert=return_due"
                                class="text-xs font-medium text-red-700 hover:underline"
                            >
                                Filter Retur
                            </Link>
                        </div>

                        <div class="table-wrapper">
                            <table class="w-full min-w-[30rem] border-collapse text-left text-sm">
                                <thead
                                    class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                                >
                                    <tr>
                                        <th class="px-3 py-2.5">Kantong</th>
                                        <th class="px-3 py-2.5">Gol / Komp</th>
                                        <th class="px-3 py-2.5">Retur / Exp</th>
                                        <th class="px-3 py-2.5">Peringatan</th>
                                    </tr>
                                </thead>
                                <tbody v-if="priority_alerts.length === 0">
                                    <tr>
                                        <td colspan="4" class="px-3 py-8 text-center text-xs text-zinc-500">
                                            Tidak ada kantong mendekati jadwal retur maupun kedaluwarsa.
                                        </td>
                                    </tr>
                                </tbody>
                                <tbody v-else class="divide-y divide-zinc-200">
                                    <tr v-for="alert in priority_alerts" :key="alert.id">
                                        <td class="px-3 py-2.5 font-mono text-xs font-semibold">
                                            <Link
                                                :href="`/blood-units/${alert.id}`"
                                                class="text-red-700 hover:underline"
                                            >
                                                {{ alert.bag_number }}
                                            </Link>
                                        </td>
                                        <td class="px-3 py-2.5 text-xs font-semibold text-zinc-900">
                                            {{ alert.blood_group_label }} · {{ alert.component_code }}
                                        </td>
                                        <td class="px-3 py-2.5 text-xs text-zinc-700">
                                            <p>Retur: {{ formatDate(alert.return_due_date) }}</p>
                                            <p class="text-zinc-500">Exp: {{ formatTimestamp(alert.expires_at) }}</p>
                                        </td>
                                        <td class="px-3 py-2.5">
                                            <span
                                                class="inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium"
                                                :class="alertBadge(alert.alert_kind).cls"
                                            >
                                                {{ alertBadge(alert.alert_kind).label }}
                                            </span>
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>

                    <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs">
                        <h2 class="mb-4 text-base font-semibold text-zinc-900">Aktivitas Mutasi Stok Terbaru</h2>
                        <div class="table-wrapper">
                            <table class="w-full min-w-[30rem] border-collapse text-left text-sm">
                                <thead
                                    class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                                >
                                    <tr>
                                        <th class="px-3 py-2.5">Waktu</th>
                                        <th class="px-3 py-2.5">Kantong</th>
                                        <th class="px-3 py-2.5">Aksi</th>
                                        <th class="px-3 py-2.5">Status</th>
                                    </tr>
                                </thead>
                                <tbody v-if="recent_movements.length === 0">
                                    <tr>
                                        <td colspan="4" class="px-3 py-8 text-center text-xs text-zinc-500">
                                            Belum ada aktivitas mutasi stok darah.
                                        </td>
                                    </tr>
                                </tbody>
                                <tbody v-else class="divide-y divide-zinc-200">
                                    <tr v-for="m in recent_movements" :key="m.id">
                                        <td class="px-3 py-2.5 text-xs text-zinc-600">
                                            {{ formatTimestamp(m.occurred_at) }}
                                        </td>
                                        <td class="px-3 py-2.5 font-mono text-xs font-semibold">
                                            <Link
                                                :href="`/blood-units/${m.blood_unit_id}`"
                                                class="text-red-700 hover:underline"
                                            >
                                                {{ m.bag_number }}
                                            </Link>
                                            <span class="ml-1 font-sans text-zinc-700"
                                                >({{ m.blood_group_label }})</span
                                            >
                                        </td>
                                        <td class="px-3 py-2.5 text-xs text-zinc-800">
                                            {{ MOVEMENT_ACTION_LABELS[m.action_type] }}
                                        </td>
                                        <td class="px-3 py-2.5">
                                            <span
                                                class="inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium"
                                                :class="getBloodUnitStatusMeta(m.to_status).badgeClass"
                                            >
                                                {{ getBloodUnitStatusMeta(m.to_status).label }}
                                            </span>
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>
                </div>
            </template>

            <section v-else class="rounded-2xl border border-zinc-200 bg-white p-6 text-sm text-zinc-600 shadow-xs">
                <p class="font-semibold text-zinc-900">Ringkasan stok darah tidak tersedia untuk akun Anda.</p>
                <p class="mt-1">
                    Hubungi administrator BDRS jika Anda memerlukan izin <code class="font-mono">blood_units.view</code>
                    untuk melihat metrik inventaris dan peringatan stok.
                </p>
            </section>
        </div>
    </AppLayout>
</template>
