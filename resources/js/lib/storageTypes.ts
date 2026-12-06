import type { StorageType } from '@/types';

export interface StorageTypeOption {
    value: StorageType;
    label: string;
    hint: string;
    badgeClass: string;
}

export const STORAGE_TYPE_OPTIONS: readonly StorageTypeOption[] = [
    {
        value: 'chiller',
        label: 'Chiller (Blood Bank Refrigerator)',
        hint: 'Penyimpanan darah utuh & PRC (+2°C s.d. +6°C)',
        badgeClass: 'bg-sky-50 text-sky-800 ring-1 ring-sky-200',
    },
    {
        value: 'cool_box',
        label: 'Cool Box',
        hint: 'Kontainer portabel berpendingin untuk transportasi darah',
        badgeClass: 'bg-teal-50 text-teal-800 ring-1 ring-teal-200',
    },
    {
        value: 'freezer',
        label: 'Freezer (Ultra-Low / Plasma)',
        hint: 'Penyimpanan FFP & kriopresipitat (≤ -20°C / -30°C)',
        badgeClass: 'bg-indigo-50 text-indigo-800 ring-1 ring-indigo-200',
    },
    {
        value: 'platelet_agitator',
        label: 'Platelet Agitator & Incubator',
        hint: 'Penyimpanan trombosit dengan pengocokan kontinyu (+20°C s.d. +24°C)',
        badgeClass: 'bg-amber-50 text-amber-800 ring-1 ring-amber-200',
    },
    {
        value: 'other',
        label: 'Lainnya',
        hint: 'Unit penyimpanan khusus atau cadangan lainnya',
        badgeClass: 'bg-zinc-100 text-zinc-800 ring-1 ring-zinc-200',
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
