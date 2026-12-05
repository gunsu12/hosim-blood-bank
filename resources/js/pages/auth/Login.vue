<script setup lang="ts">
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import { ref } from 'vue';

import type { SharedProps } from '@/types';

const page = usePage<SharedProps>();

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

const showPassword = ref(false);
const emailInput = ref<HTMLInputElement | null>(null);
const passwordInput = ref<HTMLInputElement | null>(null);

function submit() {
    form.post('/login', {
        onError: (errors) => {
            if (errors.email) {
                emailInput.value?.focus();
            } else if (errors.password) {
                passwordInput.value?.focus();
            }
        },
        onFinish: () => {
            form.reset('password');
        },
    });
}
</script>

<template>
    <Head title="Masuk" />

    <div class="flex min-h-screen flex-col items-center justify-center bg-zinc-50 px-4 py-10 text-zinc-900">
        <div class="w-full max-w-md rounded-2xl border border-zinc-200 bg-white p-6 shadow-sm sm:p-8">
            <div class="mb-6">
                <Link
                    href="/"
                    class="inline-flex items-center gap-2 text-xs font-semibold tracking-wide text-red-700 uppercase hover:text-red-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    <span class="inline-block size-2 rounded-full bg-red-600" aria-hidden="true" />
                    Bank Darah
                </Link>
                <h1 id="login-heading" class="mt-3 text-2xl font-semibold tracking-tight text-zinc-900">
                    Masuk ke akun Anda
                </h1>
                <p class="mt-1 text-sm text-zinc-600">Masukkan email dan kata sandi untuk melanjutkan.</p>
            </div>

            <div
                v-if="page.props.status"
                role="status"
                aria-live="polite"
                class="mb-5 rounded-lg border border-emerald-300 bg-emerald-50 px-4 py-3 text-sm text-emerald-900"
            >
                {{ page.props.status }}
            </div>

            <form
                action="/login"
                method="post"
                aria-labelledby="login-heading"
                class="space-y-5"
                @submit.prevent="submit"
            >
                <div>
                    <label for="email" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Email <span aria-hidden="true" class="text-red-600">*</span>
                    </label>
                    <input
                        id="email"
                        ref="emailInput"
                        v-model="form.email"
                        name="email"
                        type="email"
                        autocomplete="username"
                        spellcheck="false"
                        autocapitalize="none"
                        autocorrect="off"
                        enterkeyhint="next"
                        required
                        :aria-invalid="Boolean(form.errors.email)"
                        :aria-describedby="form.errors.email ? 'email-error' : undefined"
                        class="block min-h-12 w-full rounded-lg border bg-white px-3.5 py-2.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                        :class="form.errors.email ? 'border-red-600' : 'border-zinc-400'"
                        placeholder="nama@contoh.com"
                        @input="form.clearErrors('email')"
                    />
                    <p
                        v-if="form.errors.email"
                        id="email-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.email }}</span>
                    </p>
                </div>

                <div>
                    <label for="password" class="mb-1.5 block text-sm font-medium text-zinc-900">
                        Kata Sandi <span aria-hidden="true" class="text-red-600">*</span>
                    </label>
                    <div class="relative">
                        <input
                            id="password"
                            ref="passwordInput"
                            v-model="form.password"
                            name="password"
                            :type="showPassword ? 'text' : 'password'"
                            autocomplete="current-password"
                            enterkeyhint="done"
                            required
                            :aria-invalid="Boolean(form.errors.password)"
                            :aria-describedby="form.errors.password ? 'password-error' : undefined"
                            class="block min-h-12 w-full rounded-lg border bg-white py-2.5 pr-12 pl-3.5 text-base text-zinc-900 placeholder:text-zinc-400 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            :class="form.errors.password ? 'border-red-600' : 'border-zinc-400'"
                            @input="form.clearErrors('password')"
                        />
                        <button
                            type="button"
                            :aria-pressed="showPassword"
                            :aria-label="showPassword ? 'Sembunyikan kata sandi' : 'Tampilkan kata sandi'"
                            class="absolute inset-y-0 right-0 flex min-w-12 items-center justify-center rounded-r-lg text-zinc-600 hover:text-zinc-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                            @click="showPassword = !showPassword"
                        >
                            <svg
                                v-if="!showPassword"
                                aria-hidden="true"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.75"
                                class="size-5"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M2.036 12.322a1.012 1.012 0 0 1 0-.639C3.423 7.51 7.36 4.5 12 4.5c4.638 0 8.573 3.007 9.963 7.178.07.207.07.431 0 .639C20.577 16.49 16.64 19.5 12 19.5c-4.638 0-8.573-3.007-9.963-7.178Z"
                                />
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z"
                                />
                            </svg>
                            <svg
                                v-else
                                aria-hidden="true"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.75"
                                class="size-5"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M3.98 8.223A10.477 10.477 0 0 0 1.934 12C3.226 16.338 7.244 19.5 12 19.5c.993 0 1.953-.138 2.863-.395M6.228 6.228A10.451 10.451 0 0 1 12 4.5c4.756 0 8.773 3.162 10.065 7.498a10.522 10.522 0 0 1-4.293 5.774M6.228 6.228 3 3m3.228 3.228 3.65 3.65m7.894 7.894L21 21m-3.228-3.228-3.65-3.65m0 0a3 3 0 1 0-4.243-4.243m4.242 4.242L9.88 9.88"
                                />
                            </svg>
                        </button>
                    </div>
                    <p
                        v-if="form.errors.password"
                        id="password-error"
                        role="alert"
                        class="mt-1.5 flex items-center gap-1.5 text-sm font-medium text-red-700"
                    >
                        <svg aria-hidden="true" viewBox="0 0 20 20" fill="currentColor" class="size-4 shrink-0">
                            <path
                                fill-rule="evenodd"
                                d="M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Zm-8-5a.75.75 0 0 1 .75.75v4.5a.75.75 0 0 1-1.5 0v-4.5A.75.75 0 0 1 10 5Zm0 10a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z"
                                clip-rule="evenodd"
                            />
                        </svg>
                        <span>{{ form.errors.password }}</span>
                    </p>
                </div>

                <div class="flex items-center gap-2.5">
                    <input
                        id="remember"
                        v-model="form.remember"
                        name="remember"
                        type="checkbox"
                        class="size-4 rounded border-zinc-400 accent-red-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                    />
                    <label for="remember" class="cursor-pointer py-1 text-sm text-zinc-700 select-none">
                        Ingat saya
                    </label>
                </div>

                <button
                    type="submit"
                    :disabled="form.processing"
                    class="flex min-h-12 w-full items-center justify-center rounded-lg bg-red-600 px-4 py-2.5 text-base font-semibold text-white transition hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 disabled:cursor-not-allowed disabled:opacity-60"
                >
                    {{ form.processing ? 'Memproses...' : 'Masuk' }}
                </button>
            </form>

            <p class="mt-6 text-center text-sm text-zinc-600">
                Belum punya akun?
                <Link
                    href="/register"
                    class="font-medium text-red-700 underline underline-offset-4 hover:text-red-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                >
                    Daftar
                </Link>
            </p>
        </div>
    </div>
</template>
