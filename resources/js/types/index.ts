import type { PageProps } from '@inertiajs/core';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface SharedProps extends PageProps {
    name: string;
    status: string | null;
    auth: {
        user: AuthUser | null;
        roles: string[];
        permissions: string[];
        is_super_admin: boolean;
    };
}

export type RegionLevel = 'province' | 'city' | 'district' | 'village';

export interface AdministrativeRegionOption {
    code: string;
    kemendagri_code: string;
    parent_code: string | null;
    level: RegionLevel;
    name: string;
    postal_code: string | null;
}

export interface RegionHierarchy {
    province: AdministrativeRegionOption | null;
    city: AdministrativeRegionOption | null;
    district: AdministrativeRegionOption | null;
    village: AdministrativeRegionOption | null;
}

export interface Supplier {
    uuid: string;
    name: string;
    location: string;
    province_code: string | null;
    city_code: string | null;
    district_code: string | null;
    village_code: string | null;
    postal_code: string | null;
    rt: string | null;
    rw: string | null;
    call_center: string | null;
    whatsapp: string | null;
    email: string | null;
    website: string | null;
    latitude: string | null;
    longitude: string | null;
    addresses: string;
    contact_person: string | null;
    is_active: boolean;
    pks_number: string | null;
    created_at: string;
    updated_at: string;
}

export interface SupplierFilters {
    search: string | null;
}

export interface LocationOption {
    id: string;
    name: string;
}

export interface Location {
    id: string;
    name: string;
    description: string | null;
    created_at: string;
    updated_at: string;
    storages_count?: number;
    storages?: Storage[];
}

export interface LocationFilters {
    search: string | null;
}

export type StorageType = 'chiller' | 'cool_box' | 'freezer' | 'platelet_agitator' | 'other';

export interface Storage {
    id: string;
    location_id: string;
    name: string;
    description: string | null;
    type: StorageType;
    created_at: string;
    updated_at: string;
    location?: Location;
}

export interface StorageFilters {
    search: string | null;
    location_id: string | null;
    type: StorageType | null;
}

export interface Permission {
    id: string;
    name: string;
    slug: string;
    module: string;
    description: string | null;
    created_at: string;
    updated_at: string;
}

export interface Role {
    id: string;
    name: string;
    slug: string;
    description: string | null;
    is_system: boolean;
    created_at: string;
    updated_at: string;
    permissions_count?: number;
    users_count?: number;
    permissions?: Permission[];
    users?: AuthUser[];
}

export interface RoleOption {
    id: string;
    name: string;
    slug: string;
    is_system: boolean;
}

export interface RoleFilters {
    search: string | null;
}

export interface ManagedUser extends AuthUser {
    roles?: Role[];
}

export interface UserFilters {
    search: string | null;
    role_id: string | null;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    page?: number | null;
    active: boolean;
}

export interface Paginated<T> {
    current_page: number;
    data: T[];
    first_page_url: string;
    from: number | null;
    last_page: number;
    last_page_url: string;
    links: PaginationLink[];
    next_page_url: string | null;
    path: string;
    per_page: number;
    prev_page_url: string | null;
    to: number | null;
    total: number;
}
