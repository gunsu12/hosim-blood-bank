<script setup lang="ts">
import { computed } from 'vue';

type ButtonVariant = 'primary' | 'secondary' | 'info' | 'warning';
type ButtonSize = 'sm' | 'md' | 'lg';

const props = withDefaults(
    defineProps<{
        variant?: ButtonVariant;
        size?: ButtonSize;
        type?: 'button' | 'submit' | 'reset';
        disabled?: boolean;
        loading?: boolean;
    }>(),
    {
        variant: 'primary',
        size: 'md',
        type: 'button',
        disabled: false,
        loading: false,
    },
);

const variantClasses: Record<ButtonVariant, string> = {
    primary: 'bg-red-600 text-white hover:bg-red-700 hover:shadow-sm focus-visible:outline-red-700',
    secondary:
        'border border-zinc-300 bg-white text-zinc-800 hover:bg-zinc-100 hover:shadow-xs focus-visible:outline-zinc-700',
    info: 'bg-sky-600 text-white hover:bg-sky-700 hover:shadow-sm focus-visible:outline-sky-700',
    warning: 'bg-amber-400 text-zinc-950 hover:bg-amber-500 hover:shadow-sm focus-visible:outline-amber-700',
};

const sizeClasses: Record<ButtonSize, string> = {
    sm: 'min-h-9 px-3 py-1.5 text-xs',
    md: 'min-h-11 px-4 py-2 text-sm',
    lg: 'min-h-12 px-5 py-2.5 text-base',
};

const buttonClasses = computed(() => [
    'inline-flex items-center justify-center gap-2 rounded-lg font-medium transition-[background-color,box-shadow,transform] duration-150 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 motion-safe:active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-60 disabled:shadow-none disabled:active:scale-100',
    variantClasses[props.variant],
    sizeClasses[props.size],
]);
</script>

<template>
    <button :type="type" :disabled="disabled || loading" :aria-busy="loading || undefined" :class="buttonClasses">
        <svg v-if="loading" aria-hidden="true" viewBox="0 0 24 24" fill="none" class="size-4 shrink-0 animate-spin">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="3" />
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 0 1 8-8V1.5C6.201 1.5 1.5 6.201 1.5 12H4Z" />
        </svg>
        <slot />
    </button>
</template>
