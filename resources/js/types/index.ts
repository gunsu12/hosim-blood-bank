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

export type SupplierType = 'utd_pmi' | 'utd_rs' | 'bdrs_partner' | 'other';

export interface Supplier {
    uuid: string;
    name: string;
    facility_code: string | null;
    supplier_type: SupplierType;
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
    pks_valid_until: string | null;
    default_retention_days: number | null;
    default_return_before_expiry_days: number | null;
    return_policy_notes: string | null;
    created_at: string;
    updated_at: string;
}

export interface SupplierFilters {
    search: string | null;
    supplier_type: SupplierType | null;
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
export type StorageStatus = 'active' | 'maintenance' | 'out_of_service';

export interface Storage {
    id: string;
    location_id: string;
    code: string | null;
    name: string;
    description: string | null;
    type: StorageType;
    capacity: number | null;
    min_temp_c: string | null;
    max_temp_c: string | null;
    status: StorageStatus;
    last_calibrated_at: string | null;
    next_calibration_at: string | null;
    created_at: string;
    updated_at: string;
    location?: Location;
}

export interface StorageFilters {
    search: string | null;
    location_id: string | null;
    type: StorageType | null;
    status: StorageStatus | null;
}

export interface BloodComponent {
    id: string;
    code: string;
    name: string;
    isbt_code: string | null;
    required_storage_type: StorageType;
    min_temp_c: string;
    max_temp_c: string;
    default_shelf_life_days: number;
    default_volume_ml: number | null;
    min_stock_threshold: number;
    is_returnable: boolean;
    is_active: boolean;
    description: string | null;
    created_at: string;
    updated_at: string;
}

export interface BloodComponentFilters {
    search: string | null;
    required_storage_type: StorageType | null;
    is_active: boolean | null;
}

export type ReceiptVerificationMode = 'direct_available' | 'two_step_verification';

export interface SystemSetting {
    id: string;
    key: string;
    receipt_verification_mode: ReceiptVerificationMode;
    return_due_warning_days: number;
    expiry_warning_days: number;
    default_min_stock_threshold: number;
    enforce_storage_component_match: boolean;
    enforce_storage_capacity: boolean;
    max_room_temp_return_minutes: number;
    updated_by: number | null;
    created_at: string;
    updated_at: string;
}

export interface SystemSettingUpdater {
    id: number;
    name: string;
    email: string;
}

export type SupplyScheme = 'dropping' | 'patient_request';
export type TransportCondition = 'good' | 'warning' | 'compromised';
export type BloodReceiptStatus = 'draft' | 'verified' | 'rejected';

export interface BloodReceipt {
    id: string;
    receipt_number: string;
    delivery_note_number: string | null;
    supplier_uuid: string;
    supply_scheme: SupplyScheme;
    retention_days: number | null;
    return_due_date: string | null;
    received_at: string;
    arrival_temp_c: string | null;
    transport_condition: TransportCondition;
    delivered_by: string | null;
    received_by: number;
    verified_by: number | null;
    verified_at: string | null;
    status: BloodReceiptStatus;
    notes: string | null;
    created_at: string;
    updated_at: string;
    blood_units_count?: number;
    supplier?: Supplier;
    receiver?: AuthUser;
    verifier?: AuthUser | null;
    blood_units?: BloodUnit[];
}

export interface BloodReceiptFilters {
    search: string | null;
    supplier_uuid: string | null;
    supply_scheme: SupplyScheme | null;
    status: BloodReceiptStatus | null;
}

export type AboGroup = 'A' | 'B' | 'AB' | 'O';
export type Rhesus = 'positive' | 'negative';
export type BagType = 'single' | 'double' | 'triple' | 'quadruple' | 'apheresis';
export type Anticoagulant = 'cpd' | 'cpda1' | 'cpd_sagm' | 'acd' | 'other';
export type ImltdStatus = 'non_reactive' | 'pending' | 'reactive';
export type PhysicalCheckStatus = 'pass' | 'leak' | 'hemolysis' | 'clot' | 'discolored' | 'other_defect';
export type BloodUnitStatus =
    | 'quarantined'
    | 'available'
    | 'reserved'
    | 'return_scheduled'
    | 'returned_to_supplier'
    | 'issued'
    | 'transfused'
    | 'expired'
    | 'discarded';

export type BloodUnitMovementType =
    | 'receive'
    | 'release_to_available'
    | 'move_storage'
    | 'reserve'
    | 'release_reservation'
    | 'schedule_return'
    | 'cancel_return'
    | 'return_to_supplier'
    | 'issue'
    | 'return_from_ward'
    | 'transfused'
    | 'quarantine'
    | 'expire'
    | 'discard';

export interface BloodUnitMovement {
    id: string;
    blood_unit_id: string;
    action_type: BloodUnitMovementType;
    from_storage_id: string | null;
    to_storage_id: string | null;
    from_status: BloodUnitStatus | null;
    to_status: BloodUnitStatus;
    actor_id: number;
    reason: string | null;
    occurred_at: string;
    created_at: string;
    from_storage?: Storage | null;
    to_storage?: Storage | null;
    actor?: AuthUser;
}

export interface BloodUnit {
    id: string;
    bag_number: string;
    division_code: string;
    tube_number: string | null;
    isbt_product_code: string | null;
    parent_unit_id: string | null;
    supplier_uuid: string;
    blood_receipt_id: string | null;
    blood_component_id: string;
    storage_id: string | null;
    shelf_position: string | null;
    abo_group: AboGroup;
    rhesus: Rhesus;
    volume_ml: number;
    bag_type: BagType;
    anticoagulant: Anticoagulant;
    special_attributes: string | null;
    collected_at: string;
    processed_at: string | null;
    received_at: string;
    return_due_date: string | null;
    expires_at: string;
    imltd_status: ImltdStatus;
    physical_check_status: PhysicalCheckStatus;
    blood_group_confirmed: boolean;
    cold_chain_compromised: boolean;
    status: BloodUnitStatus;
    status_reason: string | null;
    created_by: number;
    updated_by: number | null;
    created_at: string;
    updated_at: string;
    supplier?: Supplier;
    blood_receipt?: BloodReceipt | null;
    blood_component?: BloodComponent;
    storage?: Storage | null;
    movements?: BloodUnitMovement[];
}

export interface BloodUnitFilters {
    search: string | null;
    blood_component_id: string | null;
    abo_group: AboGroup | null;
    rhesus: Rhesus | null;
    status: BloodUnitStatus | null;
    storage_id: string | null;
    supplier_uuid: string | null;
    alert: string | null;
}

export interface DashboardKpis {
    total_available: number;
    pending_verification_units: number;
    pending_receipts: number;
    return_due_soon_count: number;
    near_expiry_count: number;
    critical_blood_groups_count: number;
    min_stock_threshold: number;
    return_due_warning_days: number;
    expiry_warning_days: number;
}

export interface BloodGroupStockItem {
    abo_group: AboGroup;
    rhesus: Rhesus;
    label: string;
    count: number;
    status: 'empty' | 'critical' | 'safe';
}

export interface ComponentStockItem {
    id: string;
    code: string;
    name: string;
    count: number;
    min_stock_threshold: number;
}

export interface PriorityAlertItem {
    id: string;
    bag_number: string;
    division_code: string;
    blood_group_label: string;
    component_code: string;
    storage_name: string | null;
    return_due_date: string | null;
    expires_at: string;
    alert_kind: 'return_overdue' | 'return_due' | 'expired' | 'near_expiry';
}

export interface RecentMovementItem {
    id: string;
    blood_unit_id: string;
    bag_number: string;
    blood_group_label: string;
    action_type: BloodUnitMovementType;
    to_status: BloodUnitStatus;
    actor_name: string;
    occurred_at: string;
    reason: string | null;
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
