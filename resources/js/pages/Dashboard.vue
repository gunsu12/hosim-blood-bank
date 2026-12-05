<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { ref } from 'vue';

import AppButton from '@/components/AppButton.vue';
import AppLayout from '@/layouts/AppLayout.vue';
import type { AuthUser } from '@/types';

defineProps<{
    user: AuthUser;
}>();

const lastClicked = ref<string | null>(null);

const kpiCards = [
    {
        label: 'Total Stok Darah',
        value: '0 kantong',
        note: '8 golongan terpantau',
    },
    {
        label: 'Permintaan Aktif',
        value: '0 permintaan',
        note: 'Menunggu crossmatch',
    },
    {
        label: 'Donor Hari Ini',
        value: '0 kantong',
        note: 'Belum ada pencatatan',
    },
    {
        label: 'Stok Kritis',
        value: '0 golongan',
        note: 'Ambang batas < 5 kantong',
    },
];

const bloodTypes = ['A+', 'A-', 'B+', 'B-', 'AB+', 'AB-', 'O+', 'O-'];
</script>

<template>
    <Head title="Dashboard" />

    <AppLayout :user="user" title="Dashboard" subtitle="Ringkasan operasional Bank Darah Rumah Sakit">
        <div class="mx-auto max-w-6xl space-y-6">
            <!-- Welcome Banner -->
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

            <!-- Button Component Showcase -->
            <section
                aria-labelledby="button-showcase-heading"
                class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs"
            >
                <div class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
                    <div>
                        <h2 id="button-showcase-heading" class="text-base font-semibold text-zinc-900">
                            Contoh Komponen Button
                        </h2>
                        <p class="text-xs text-zinc-600">
                            Komponen reusable
                            <code class="rounded bg-zinc-100 px-1 py-0.5 text-[11px]">AppButton.vue</code>
                            dengan varian Primary, Secondary, Info, dan Warning.
                        </p>
                    </div>
                    <p
                        role="status"
                        aria-live="polite"
                        class="inline-flex w-fit items-center rounded-full bg-zinc-100 px-3 py-1 text-xs font-medium text-zinc-700"
                    >
                        {{ lastClicked ? `Terakhir diklik: ${lastClicked}` : 'Klik salah satu tombol untuk mencoba' }}
                    </p>
                </div>

                <div class="mt-5 space-y-5">
                    <div>
                        <p class="mb-2.5 text-xs font-semibold tracking-wider text-zinc-500 uppercase">Varian Utama</p>
                        <div class="flex flex-wrap items-center gap-3">
                            <AppButton variant="primary" @click="lastClicked = 'Primary'">Primary</AppButton>
                            <AppButton variant="secondary" @click="lastClicked = 'Secondary'">Secondary</AppButton>
                            <AppButton variant="info" @click="lastClicked = 'Info'">Info</AppButton>
                            <AppButton variant="warning" @click="lastClicked = 'Warning'">Warning</AppButton>
                        </div>
                    </div>

                    <div class="border-t border-zinc-100 pt-4">
                        <p class="mb-2.5 text-xs font-semibold tracking-wider text-zinc-500 uppercase">
                            Ukuran &amp; State
                        </p>
                        <div class="flex flex-wrap items-center gap-3">
                            <AppButton variant="primary" size="sm" @click="lastClicked = 'Small (sm)'">Small</AppButton>
                            <AppButton variant="secondary" size="md" @click="lastClicked = 'Medium (md)'">
                                Medium
                            </AppButton>
                            <AppButton variant="info" size="lg" @click="lastClicked = 'Large (lg)'">Large</AppButton>
                            <AppButton variant="primary" disabled>Disabled</AppButton>
                            <AppButton variant="warning" loading>Memproses...</AppButton>
                        </div>
                    </div>
                </div>
            </section>

            <!-- KPI Summary Cards -->
            <section aria-label="Ringkasan metrik utama" class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <article
                    v-for="card in kpiCards"
                    :key="card.label"
                    class="rounded-2xl border border-zinc-200 bg-white p-5 shadow-xs"
                >
                    <p class="text-xs font-medium text-zinc-600">{{ card.label }}</p>
                    <p class="mt-2 text-2xl font-semibold tracking-tight text-zinc-900">{{ card.value }}</p>
                    <p class="mt-1 text-xs text-zinc-500">{{ card.note }}</p>
                </article>
            </section>

            <!-- Blood Type Inventory -->
            <section
                aria-labelledby="blood-stock-heading"
                class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs"
            >
                <div class="flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                    <div>
                        <h2 id="blood-stock-heading" class="text-base font-semibold text-zinc-900">
                            Stok per Golongan Darah (ABO &amp; Rhesus)
                        </h2>
                        <p class="text-xs text-zinc-600">
                            Pantauan ketersediaan kantong darah berdasarkan golongan dan rhesus.
                        </p>
                    </div>
                    <span class="text-xs font-medium text-zinc-500">Data awal belum diisi</span>
                </div>

                <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <div
                        v-for="bloodType in bloodTypes"
                        :key="bloodType"
                        class="rounded-xl border border-zinc-200 bg-zinc-50/70 p-4"
                    >
                        <div class="flex items-center justify-between gap-2">
                            <span
                                class="inline-flex min-w-10 items-center justify-center rounded-lg bg-red-100 px-2.5 py-1 text-sm font-bold text-red-700"
                            >
                                {{ bloodType }}
                            </span>
                            <span class="text-[11px] font-medium text-zinc-500">Belum diisi</span>
                        </div>
                        <p class="mt-3 text-lg font-semibold text-zinc-900">0 kantong</p>
                    </div>
                </div>
            </section>

            <!-- Activity Table & Account Info -->
            <div class="grid grid-cols-1 gap-6 xl:grid-cols-3">
                <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs xl:col-span-2">
                    <div
                        tabindex="0"
                        role="region"
                        aria-labelledby="recent-activity-caption"
                        class="table-wrapper focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    >
                        <table class="w-full min-w-[34rem] border-collapse text-left text-sm">
                            <caption
                                id="recent-activity-caption"
                                class="mb-4 caption-top text-left text-base font-semibold text-zinc-900"
                            >
                                Aktivitas &amp; Permintaan Terbaru
                            </caption>
                            <thead
                                class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold text-zinc-600 uppercase"
                            >
                                <tr>
                                    <th scope="col" class="px-3 py-2.5">Tanggal</th>
                                    <th scope="col" class="px-3 py-2.5">Pasien / Unit</th>
                                    <th scope="col" class="px-3 py-2.5">Golongan</th>
                                    <th scope="col" class="px-3 py-2.5">Jumlah</th>
                                    <th scope="col" class="px-3 py-2.5">Status</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td colspan="5" class="px-3 py-8 text-center text-sm text-zinc-500">
                                        Belum ada data permintaan atau distribusi darah.
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>

                <section
                    aria-labelledby="account-info-heading"
                    class="flex flex-col justify-between rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs xl:col-span-1"
                >
                    <div>
                        <h2 id="account-info-heading" class="text-base font-semibold text-zinc-900">Informasi Akun</h2>
                        <dl class="mt-4 space-y-3 text-sm">
                            <div class="flex flex-col gap-0.5 border-b border-zinc-100 pb-2.5">
                                <dt class="text-xs font-medium text-zinc-500">Nama</dt>
                                <dd class="font-medium text-zinc-900">{{ user.name }}</dd>
                            </div>
                            <div class="flex flex-col gap-0.5 border-b border-zinc-100 pb-2.5">
                                <dt class="text-xs font-medium text-zinc-500">Email</dt>
                                <dd class="break-all font-medium text-zinc-900">{{ user.email }}</dd>
                            </div>
                            <div class="flex flex-col gap-0.5">
                                <dt class="text-xs font-medium text-zinc-500">Status Verifikasi</dt>
                                <dd>
                                    <span
                                        class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
                                        :class="
                                            user.email_verified_at
                                                ? 'bg-emerald-50 text-emerald-800'
                                                : 'bg-amber-50 text-amber-800'
                                        "
                                    >
                                        {{ user.email_verified_at ? 'Terverifikasi' : 'Belum diverifikasi' }}
                                    </span>
                                </dd>
                            </div>
                        </dl>
                    </div>

                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        class="mt-6 flex min-h-11 w-full items-center justify-center rounded-lg border border-zinc-300 bg-white px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    >
                        Keluar dari Sesi
                    </Link>
                </section>
            </div>
        </div>
    </AppLayout>
</template>
