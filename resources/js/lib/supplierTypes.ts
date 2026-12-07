import type { SupplierType } from '@/types';

export interface SupplierTypeOption {
    value: SupplierType;
    label: string;
    badgeClass: string;
}

export const SUPPLIER_TYPE_OPTIONS: readonly SupplierTypeOption[] = [
    {
        value: 'utd_pmi',
        label: 'UTD / UPTD PMI',
        badgeClass: 'bg-red-50 text-red-800 ring-1 ring-red-200',
    },
    {
        value: 'utd_rs',
        label: 'UTD Rumah Sakit',
        badgeClass: 'bg-sky-50 text-sky-800 ring-1 ring-sky-200',
    },
    {
        value: 'bdrs_partner',
        label: 'BDRS Mitra',
        badgeClass: 'bg-teal-50 text-teal-800 ring-1 ring-teal-200',
    },
    {
        value: 'other',
        label: 'Lainnya',
        badgeClass: 'bg-zinc-100 text-zinc-800 ring-1 ring-zinc-200',
    },
] as const;

const SUPPLIER_TYPE_MAP: Record<SupplierType, SupplierTypeOption> = SUPPLIER_TYPE_OPTIONS.reduce(
    (acc, option) => {
        acc[option.value] = option;
        return acc;
    },
    {} as Record<SupplierType, SupplierTypeOption>,
);

export function getSupplierTypeMeta(type: SupplierType): SupplierTypeOption {
    return SUPPLIER_TYPE_MAP[type] ?? SUPPLIER_TYPE_MAP.other;
}
