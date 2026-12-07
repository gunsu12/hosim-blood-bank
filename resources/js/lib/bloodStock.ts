import type {
    AboGroup,
    Anticoagulant,
    BagType,
    BloodReceiptStatus,
    BloodUnitMovementType,
    BloodUnitStatus,
    ImltdStatus,
    PhysicalCheckStatus,
    Rhesus,
    SupplyScheme,
    TransportCondition,
} from '@/types';

export const ABO_OPTIONS: readonly { value: AboGroup; label: string }[] = [
    { value: 'A', label: 'A' },
    { value: 'B', label: 'B' },
    { value: 'AB', label: 'AB' },
    { value: 'O', label: 'O' },
];

export const RHESUS_OPTIONS: readonly { value: Rhesus; label: string; short: string }[] = [
    { value: 'positive', label: 'Positif (+)', short: '+' },
    { value: 'negative', label: 'Negatif (-)', short: '-' },
];

export const BAG_TYPE_OPTIONS: readonly { value: BagType; label: string }[] = [
    { value: 'single', label: 'Single Bag' },
    { value: 'double', label: 'Double Bag' },
    { value: 'triple', label: 'Triple Bag' },
    { value: 'quadruple', label: 'Quadruple Bag' },
    { value: 'apheresis', label: 'Apheresis' },
];

export const ANTICOAGULANT_OPTIONS: readonly { value: Anticoagulant; label: string }[] = [
    { value: 'cpda1', label: 'CPDA-1' },
    { value: 'cpd_sagm', label: 'CPD + SAGM' },
    { value: 'cpd', label: 'CPD' },
    { value: 'acd', label: 'ACD' },
    { value: 'other', label: 'Lainnya' },
];

export const IMLTD_STATUS_OPTIONS: readonly { value: ImltdStatus; label: string }[] = [
    { value: 'non_reactive', label: 'Non-Reaktif (Lolos)' },
    { value: 'pending', label: 'Menunggu Hasil' },
    { value: 'reactive', label: 'Reaktif (Karantina)' },
];

export const PHYSICAL_CHECK_OPTIONS: readonly { value: PhysicalCheckStatus; label: string }[] = [
    { value: 'pass', label: 'Lolos Pemeriksaan Fisik' },
    { value: 'leak', label: 'Kantong Bocor' },
    { value: 'hemolysis', label: 'Hemolisis' },
    { value: 'clot', label: 'Bekuan / Gumpalan' },
    { value: 'discolored', label: 'Perubahan Warna Abnormal' },
    { value: 'other_defect', label: 'Cacat Fisik Lainnya' },
];

export const SUPPLY_SCHEME_OPTIONS: readonly { value: SupplyScheme; label: string; hint: string }[] = [
    {
        value: 'dropping',
        label: 'Dropping / Konsinyasi BDRS',
        hint: 'Stok reguler mengikuti jadwal batas tanggal retur ke UTD PMI',
    },
    {
        value: 'patient_request',
        label: 'Permintaan Khusus Pasien',
        hint: 'Pasokan khusus untuk kebutuhan pasien tertentu',
    },
];

export const TRANSPORT_CONDITION_OPTIONS: readonly {
    value: TransportCondition;
    label: string;
    badgeClass: string;
}[] = [
    {
        value: 'good',
        label: 'Baik (Rantai Dingin Terjaga)',
        badgeClass: 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200',
    },
    {
        value: 'warning',
        label: 'Perlu Perhatian',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
    },
    {
        value: 'compromised',
        label: 'Rantai Dingin Terganggu',
        badgeClass: 'bg-red-50 text-red-800 ring-1 ring-red-200',
    },
];

export const RECEIPT_STATUS_OPTIONS: readonly {
    value: BloodReceiptStatus;
    label: string;
    badgeClass: string;
}[] = [
    {
        value: 'draft',
        label: 'Draft / Menunggu Verifikasi',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
    },
    {
        value: 'verified',
        label: 'Terverifikasi',
        badgeClass: 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200',
    },
    {
        value: 'rejected',
        label: 'Ditolak',
        badgeClass: 'bg-red-50 text-red-800 ring-1 ring-red-200',
    },
];

export const BLOOD_UNIT_STATUS_OPTIONS: readonly {
    value: BloodUnitStatus;
    label: string;
    badgeClass: string;
}[] = [
    {
        value: 'quarantined',
        label: 'Karantina',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
    },
    {
        value: 'available',
        label: 'Available (Siap Pakai)',
        badgeClass: 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200',
    },
    {
        value: 'reserved',
        label: 'Direservasi (Crossmatch)',
        badgeClass: 'bg-sky-50 text-sky-800 ring-1 ring-sky-200',
    },
    {
        value: 'return_scheduled',
        label: 'Dijadwalkan Retur',
        badgeClass: 'bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200',
    },
    {
        value: 'returned_to_supplier',
        label: 'Dikembalikan ke UTD',
        badgeClass: 'bg-zinc-100 text-zinc-700 ring-1 ring-zinc-300',
    },
    {
        value: 'issued',
        label: 'Didistribusikan',
        badgeClass: 'bg-teal-50 text-teal-800 ring-1 ring-teal-200',
    },
    {
        value: 'transfused',
        label: 'Selesai Transfusi',
        badgeClass: 'bg-zinc-100 text-zinc-800 ring-1 ring-zinc-300',
    },
    {
        value: 'expired',
        label: 'Kedaluwarsa',
        badgeClass: 'bg-red-50 text-red-800 ring-1 ring-red-200',
    },
    {
        value: 'discarded',
        label: 'Dimusnahkan',
        badgeClass: 'bg-red-100 text-red-900 ring-1 ring-red-300',
    },
];

export const MOVEMENT_ACTION_LABELS: Record<BloodUnitMovementType, string> = {
    receive: 'Penerimaan Awal',
    release_to_available: 'Rilis ke Available',
    move_storage: 'Pindah Penyimpanan',
    reserve: 'Reservasi Crossmatch',
    release_reservation: 'Lepas Reservasi',
    schedule_return: 'Jadwalkan Retur PMI',
    cancel_return: 'Batal Jadwal Retur',
    return_to_supplier: 'Dikembalikan ke UTD',
    issue: 'Distribusi ke Ruangan',
    return_from_ward: 'Retur dari Ruangan',
    transfused: 'Konfirmasi Transfusi',
    quarantine: 'Karantina',
    expire: 'Tandai Kedaluwarsa',
    discard: 'Dimusnahkan',
};

export function formatBloodGroup(abo: AboGroup, rhesus: Rhesus): string {
    return `${abo}${rhesus === 'positive' ? '+' : '-'}`;
}

export function getBloodUnitStatusMeta(status: BloodUnitStatus) {
    return BLOOD_UNIT_STATUS_OPTIONS.find((item) => item.value === status) ?? BLOOD_UNIT_STATUS_OPTIONS[0];
}

export function getReceiptStatusMeta(status: BloodReceiptStatus) {
    return RECEIPT_STATUS_OPTIONS.find((item) => item.value === status) ?? RECEIPT_STATUS_OPTIONS[0];
}

export function getTransportConditionMeta(condition: TransportCondition) {
    return TRANSPORT_CONDITION_OPTIONS.find((item) => item.value === condition) ?? TRANSPORT_CONDITION_OPTIONS[0];
}

export function getSupplySchemeMeta(scheme: SupplyScheme) {
    return SUPPLY_SCHEME_OPTIONS.find((item) => item.value === scheme) ?? SUPPLY_SCHEME_OPTIONS[0];
}

export function getAnticoagulantLabel(value: Anticoagulant): string {
    return ANTICOAGULANT_OPTIONS.find((item) => item.value === value)?.label ?? value;
}

export function getBagTypeLabel(value: BagType): string {
    return BAG_TYPE_OPTIONS.find((item) => item.value === value)?.label ?? value;
}

export function getImltdLabel(value: ImltdStatus): string {
    return IMLTD_STATUS_OPTIONS.find((item) => item.value === value)?.label ?? value;
}

export function getPhysicalCheckLabel(value: PhysicalCheckStatus): string {
    return PHYSICAL_CHECK_OPTIONS.find((item) => item.value === value)?.label ?? value;
}
