import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { SharedProps } from '@/types';

export function useAuth() {
    const page = usePage<SharedProps>();

    const user = computed(() => page.props.auth?.user ?? null);
    const roles = computed(() => page.props.auth?.roles ?? []);
    const permissions = computed(() => page.props.auth?.permissions ?? []);
    const isSuperAdmin = computed(() => Boolean(page.props.auth?.is_super_admin));

    function can(permission: string): boolean {
        return isSuperAdmin.value || permissions.value.includes(permission);
    }

    function canAny(requiredPermissions: readonly string[]): boolean {
        if (requiredPermissions.length === 0) return true;
        return isSuperAdmin.value || requiredPermissions.some((permission) => permissions.value.includes(permission));
    }

    function hasRole(roleSlug: string): boolean {
        return roles.value.includes(roleSlug);
    }

    return {
        user,
        roles,
        permissions,
        isSuperAdmin,
        can,
        canAny,
        hasRole,
    };
}
