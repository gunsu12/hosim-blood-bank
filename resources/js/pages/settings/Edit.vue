<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import AppButton from '@/components/AppButton.vue';
import { useAuth } from '@/composables/useAuth';
import AppLayout from '@/layouts/AppLayout.vue';
import type { ReceiptVerificationMode, SystemSetting, SystemSettingUpdater } from '@/types';

const props = defineProps<{
    setting: SystemSetting;
    updated_by_user: SystemSettingUpdater | null;
}>();

const { can } = useAuth();
const canUpdate = computed(() => can('settings.update'));

const form = useForm<{
    receipt_verification_mode: ReceiptVerificationMode;
    return_due_warning_days: number;
    expiry_warning_days: number;
    default_min_stock_threshold: number;
    enforce_storage_component_match: boolean;
    enforce_storage_capacity: boolean;
    max_room_temp_return_minutes: number;
}>({
    receipt_verification_mode: props.setting.receipt_verification_mode,
    return_due_warning_days: props.setting.return_due_warning_days,
    expiry_warning_days: props.setting.expiry_warning_days,
    default_min_stock_threshold: props.setting.default_min_stock_threshold,
    enforce_storage_component_match: props.setting.enforce_storage_component_match,
    enforce_storage_capacity: props.setting.enforce_storage_capacity,
    max_room_temp_return_minutes: props.setting.max_room_temp_return_minutes,
});

const errorEntries = computed(() => Object.entries(form.errors).filter(([, message]) => Boolean(message)));

function formatTimestamp(raw: string): string {
    const date = new Date(raw);
    if (Number.isNaN(date.getTime())) return raw;
    return date.toLocaleString('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
}

function submit() {
    if (!canUpdate.value) return;
    form.put('/settings', { preserveScroll: true });
}
</script>

<template>
    <Head title="Pengaturan Sistem BDRS" />

    <AppLayout
        title="Pengaturan Sistem"
        subtitle="Konfigurasi fleksibel SOP penerimaan darah, peringatan kedaluwarsa & retur, serta pengamanan cold chain"
    >
        <div class="mx-auto max-w-4xl space-y-6">
            <section class="rounded-2xl border border-zinc-200 bg-white p-6 shadow-xs sm:p-8">
                <div
                    class="mb-6 flex flex-col gap-2 border-b border-zinc-200 pb-4 sm:flex-row sm:items-center sm:justify-between"
                >
                    <div>
                        <h2 class="text-lg font-semibold text-zinc-900">Konfigurasi SOP Operasional BDRS</h2>
                        <p class="mt-1 text-sm text-zinc-600">
                            Sesuaikan alur kerja dan aturan pengawasan stok sesuai standar operasional rumah sakit.
                        </p>
                    </div>
                    <p v-if="updated_by_user" class="text-xs text-zinc-500">
                        Diperbarui {{ formatTimestamp(setting.updated_at) }} oleh
                        <span class="font-medium text-zinc-800">{{ updated_by_user.name }}</span>
                    </p>
                </div>

                <form action="/settings" method="post" class="space-y-8" @submit.prevent="submit">
                    <div
                        v-if="errorEntries.length > 0"
                        role="alert"
                        class="rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
                    >
                        <p class="font-semibold">Periksa kembali konfigurasi berikut:</p>
                        <ul class="mt-1 list-disc pl-5 text-xs">
                            <li v-for="[field, message] in errorEntries" :key="field">{{ message }}</li>
                        </ul>
                    </div>

                    <fieldset :disabled="!canUpdate || form.processing" class="space-y-4">
                        <legend class="text-base font-semibold text-zinc-900">
                            1. Alur Verifikasi Penerimaan Darah (SOP RS)
                        </legend>
                        <p class="text-xs text-zinc-600">
                            Menentukan status awal kantong darah ketika petugas BDRS mencatat penerimaan (dropping) dari
                            UTD PMI.
                        </p>

                        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <label
                                class="flex cursor-pointer items-start gap-3 rounded-xl border p-4 transition"
                                :class="
                                    form.receipt_verification_mode === 'two_step_verification'
                                        ? 'border-red-500 bg-red-50/50 ring-1 ring-red-500'
                                        : 'border-zinc-200 bg-white hover:border-zinc-300'
                                "
                            >
                                <input
                                    v-model="form.receipt_verification_mode"
                                    name="receipt_verification_mode"
                                    type="radio"
                                    value="two_step_verification"
                                    class="mt-1 size-4 shrink-0 accent-red-600"
                                />
                                <span>
                                    <span class="block text-sm font-semibold text-zinc-900">
                                        2 Tahap (Perlu Verifikasi / Double-Check)
                                    </span>
                                    <span class="mt-1 block text-xs text-zinc-600">
                                        Penerimaan masuk sebagai
                                        <span class="font-medium">Draft / Karantina</span> terlebih dahulu sampai
                                        verifikator memeriksa suhu datang, fisik kantong, dan surat jalan sebelum
                                        menjadi <span class="font-medium">Available</span>.
                                    </span>
                                </span>
                            </label>

                            <label
                                class="flex cursor-pointer items-start gap-3 rounded-xl border p-4 transition"
                                :class="
                                    form.receipt_verification_mode === 'direct_available'
                                        ? 'border-red-500 bg-red-50/50 ring-1 ring-red-500'
                                        : 'border-zinc-200 bg-white hover:border-zinc-300'
                                "
                            >
                                <input
                                    v-model="form.receipt_verification_mode"
                                    name="receipt_verification_mode"
                                    type="radio"
                                    value="direct_available"
                                    class="mt-1 size-4 shrink-0 accent-red-600"
                                />
                                <span>
                                    <span class="block text-sm font-semibold text-zinc-900">
                                        1 Tahap (Langsung Tersedia)
                                    </span>
                                    <span class="mt-1 block text-xs text-zinc-600">
                                        Kantong darah yang lolos cek fisik &amp; IMLTD saat input penerimaan langsung
                                        berstatus <span class="font-medium">Available</span> untuk mempercepat layanan
                                        unit dengan petugas terbatas.
                                    </span>
                                </span>
                            </label>
                        </div>
                    </fieldset>

                    <fieldset :disabled="!canUpdate || form.processing" class="space-y-4 border-t border-zinc-200 pt-6">
                        <legend class="text-base font-semibold text-zinc-900">
                            2. Ambang Peringatan Retur, Kedaluwarsa &amp; Stok Kritis
                        </legend>

                        <div class="grid grid-cols-1 gap-5 sm:grid-cols-3">
                            <div>
                                <label for="return-due-warning" class="block text-sm font-medium text-zinc-800">
                                    Peringatan Retur PMI (H-Hari)
                                </label>
                                <input
                                    id="return-due-warning"
                                    v-model.number="form.return_due_warning_days"
                                    name="return_due_warning_days"
                                    type="number"
                                    min="0"
                                    max="60"
                                    required
                                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                                <p class="mt-1 text-xs text-zinc-500">
                                    Munculkan peringatan di dashboard sebelum tanggal jatuh tempo retur ke PMI.
                                </p>
                            </div>

                            <div>
                                <label for="expiry-warning" class="block text-sm font-medium text-zinc-800">
                                    Peringatan Kedaluwarsa (H-Hari)
                                </label>
                                <input
                                    id="expiry-warning"
                                    v-model.number="form.expiry_warning_days"
                                    name="expiry_warning_days"
                                    type="number"
                                    min="0"
                                    max="90"
                                    required
                                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                                <p class="mt-1 text-xs text-zinc-500">
                                    Tandai kantong mendekati kedaluwarsa sekian hari sebelumnya.
                                </p>
                            </div>

                            <div>
                                <label for="default-min-stock" class="block text-sm font-medium text-zinc-800">
                                    Ambang Stok Kritis Default
                                </label>
                                <input
                                    id="default-min-stock"
                                    v-model.number="form.default_min_stock_threshold"
                                    name="default_min_stock_threshold"
                                    type="number"
                                    min="0"
                                    max="1000"
                                    required
                                    class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                />
                                <p class="mt-1 text-xs text-zinc-500">
                                    Batas minimum default (kantong) bila komponen belum punya ambang khusus.
                                </p>
                            </div>
                        </div>
                    </fieldset>

                    <fieldset :disabled="!canUpdate || form.processing" class="space-y-4 border-t border-zinc-200 pt-6">
                        <legend class="text-base font-semibold text-zinc-900">
                            3. Pengamanan Cold Chain &amp; Penyimpanan
                        </legend>

                        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <label
                                class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-zinc-50/70 p-4"
                            >
                                <input
                                    v-model="form.enforce_storage_component_match"
                                    name="enforce_storage_component_match"
                                    type="checkbox"
                                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                                />
                                <span>
                                    <span class="block text-sm font-medium text-zinc-900">
                                        Wajibkan Kesesuaian Komponen &amp; Penyimpanan
                                    </span>
                                    <span class="mt-0.5 block text-xs text-zinc-600">
                                        Tolak penempatan kantong ke tipe alat yang salah (mis. PRC ke Freezer atau TC ke
                                        Chiller).
                                    </span>
                                </span>
                            </label>

                            <label
                                class="flex cursor-pointer items-start gap-3 rounded-xl border border-zinc-200 bg-zinc-50/70 p-4"
                            >
                                <input
                                    v-model="form.enforce_storage_capacity"
                                    name="enforce_storage_capacity"
                                    type="checkbox"
                                    class="mt-0.5 size-4 rounded border-zinc-400 accent-red-600"
                                />
                                <span>
                                    <span class="block text-sm font-medium text-zinc-900">
                                        Batasi Kapasitas Maksimal Unit Penyimpanan
                                    </span>
                                    <span class="mt-0.5 block text-xs text-zinc-600">
                                        Cegah penambahan kantong melebihi kapasitas yang ditetapkan pada unit alat.
                                    </span>
                                </span>
                            </label>
                        </div>

                        <div class="max-w-xs">
                            <label for="max-room-temp-minutes" class="block text-sm font-medium text-zinc-800">
                                Batas Waktu di Luar Ruang Dingin untuk Retur (Menit)
                            </label>
                            <input
                                id="max-room-temp-minutes"
                                v-model.number="form.max_room_temp_return_minutes"
                                name="max_room_temp_return_minutes"
                                type="number"
                                min="5"
                                max="240"
                                required
                                class="mt-1.5 block min-h-12 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-base text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            />
                            <p class="mt-1 text-xs text-zinc-500">
                                Standar AABB/Permenkes umumnya 30 menit sebelum kantong dianggap berisiko suhu ruang.
                            </p>
                        </div>
                    </fieldset>

                    <div
                        v-if="canUpdate"
                        class="flex flex-col-reverse gap-3 border-t border-zinc-200 pt-6 sm:flex-row sm:justify-end"
                    >
                        <AppButton type="submit" variant="primary" :loading="form.processing">
                            {{ form.processing ? 'Menyimpan...' : 'Simpan Pengaturan' }}
                        </AppButton>
                    </div>
                </form>
            </section>
        </div>
    </AppLayout>
</template>
