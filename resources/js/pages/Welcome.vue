<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { onMounted, onUnmounted, ref } from 'vue';

import type { SharedProps } from '@/types';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

defineProps<{
    laravelVersion: string;
}>();

const page = usePage<SharedProps>();
const docs = 'https://laravel.com/rust/docs';

const canvas = ref<HTMLCanvasElement | null>(null);
const rendering = ref(false);

let stop: (() => void) | undefined;
let cancelled = false;

onMounted(() => {
    import('../welcome/terrain')
        .then(({ renderTerrain }) => {
            if (cancelled || !canvas.value) return;
            return renderTerrain(canvas.value);
        })
        .then((dispose) => {
            if (!dispose) return;
            if (cancelled) {
                dispose();
                return;
            }
            stop = dispose;
            rendering.value = true;
        })
        .catch(() => undefined);
});

onUnmounted(() => {
    cancelled = true;
    stop?.();
});
</script>

<template>
    <div
        class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]"
    >
        <div
            v-if="!rendering"
            class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
            :style="{ backgroundImage: `url(${sky})` }"
        />
        <canvas ref="canvas" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" />

        <nav aria-label="Autentikasi" class="absolute top-6 right-6 z-10 flex items-center gap-3">
            <Link
                v-if="page.props.auth.user"
                href="/dashboard"
                class="rounded-lg border border-zinc-300 bg-white/90 px-4 py-2 text-sm font-medium text-zinc-900 backdrop-blur transition hover:bg-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
            >
                Dashboard
            </Link>
            <template v-else>
                <Link
                    href="/login"
                    class="rounded-lg px-4 py-2 text-sm font-medium text-zinc-800 transition hover:bg-zinc-100/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    Masuk
                </Link>
                <Link
                    href="/register"
                    class="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    Daftar
                </Link>
            </template>
        </nav>

        <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
            <img
                :src="laravel"
                alt="Laravel"
                :title="`Laravel for Rust v${laravelVersion}`"
                class="h-6 w-auto opacity-65"
            />
            <a
                :href="docs"
                target="_blank"
                rel="noopener noreferrer"
                class="text-[11px] font-medium text-zinc-400 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500"
            >
                Documentation
            </a>
        </footer>
    </div>
</template>
