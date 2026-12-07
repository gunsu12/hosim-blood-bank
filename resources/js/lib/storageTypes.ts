import type { StorageStatus, StorageType } from '@/types';

export interface StorageTypeOption {
    value: StorageType;
    label: string;
    hint: string;
    badgeClass: string;
    defaultMinTemp: string;
    defaultMaxTemp: string;
}

export const STORAGE_TYPE_OPTIONS: readonly StorageTypeOption[] = [
    {
        value: 'chiller',
        label: 'Chiller (Blood Bank Refrigerator)',
        hint: 'Penyimpanan darah utuh & PRC (+2°C s.d. +6°C)',
        badgeClass: 'bg-sky-50 text-sky-800 ring-1 ring-sky-200',
        defaultMinTemp: '2.00',
        defaultMaxTemp: '6.00',
    },
    {
        value: 'cool_box',
        label: 'Cool Box',
        hint: 'Kontainer portabel berpendingin untuk transportasi darah (+2°C s.d. +10°C)',
        badgeClass: 'bg-teal-50 text-teal-800 ring-1 ring-teal-200',
        defaultMinTemp: '2.00',
        defaultMaxTemp: '10.00',
    },
    {
        value: 'freezer',
        label: 'Freezer (Ultra-Low / Plasma)',
        hint: 'Penyimpanan FFP & kriopresipitat (-30°C s.d. -18°C)',
        badgeClass: 'bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200',
        defaultMinTemp: '-30.00',
        defaultMaxTemp: '-18.00',
    },
    {
        value: 'platelet_agitator',
        label: 'Platelet Agitator & Incubator',
        hint: 'Penyimpanan trombosit dengan pengocokan kontinyu (+20°C s.d. +24°C)',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
        defaultMinTemp: '20.00',
        defaultMaxTemp: '24.00',
    },
    {
        value: 'other',
        label: 'Lainnya',
        hint: 'Unit penyimpanan khusus atau cadangan lainnya',
        badgeClass: 'bg-zinc-100 text-zinc-800 ring-1 ring-zinc-200',
        defaultMinTemp: '',
        defaultMaxTemp: '',
    },
] as const;

const STORAGE_TYPE_MAP: Record<StorageType, StorageTypeOption> = STORAGE_TYPE_OPTIONS.reduce(
    (acc, option) => {
        acc[option.value] = option;
        return acc;
    },
    {} as Record<StorageType, StorageTypeOption>,
);

export function getStorageTypeMeta(type: StorageType): StorageTypeOption {
    return STORAGE_TYPE_MAP[type] ?? STORAGE_TYPE_MAP.other;
}

export interface StorageStatusOption {
    value: StorageStatus;
    label: string;
    badgeClass: string;
    dotClass: string;
}

export const STORAGE_STATUS_OPTIONS: readonly StorageStatusOption[] = [
    {
        value: 'active',
        label: 'Aktif',
        badgeClass: 'bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200',
        dotClass: 'bg-emerald-600',
    },
    {
        value: 'maintenance',
        label: 'Pemeliharaan',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
        dotClass: 'bg-amber-500',
    },
    {
        value: 'out_of_service',
        label: 'Nonaktif / Rusak',
        badgeClass: 'bg-red-50 text-red-800 ring-1 ring-red-200',
        dotClass: 'bg-red-600',
    },
] as const;

const STORAGE_STATUS_MAP: Record<StorageStatus, StorageStatusOption> = STORAGE_STATUS_OPTIONS.reduce(
    (acc, option) => {
        acc[option.value] = option;
        return acc;
    },
    {} as Record<StorageStatus, StorageStatusOption>,
);

export function getStorageStatusMeta(status: StorageStatus): StorageStatusOption {
    return STORAGE_STATUS_MAP[status] ?? STORAGE_STATUS_MAP.active;
}
