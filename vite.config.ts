import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import vueDevTools from 'vite-plugin-vue-devtools';
import { defineConfig, lazyPlugins, type Plugin } from 'vite-plus';

const preferredEditor = process.env.LAUNCH_EDITOR ?? 'antigravity-ide';

function openInAntigravity(): Plugin {
    return {
        name: 'open-in-antigravity',
        apply: 'serve',
        configureServer(server) {
            if (preferredEditor !== 'antigravity' && preferredEditor !== 'antigravity-ide') {
                return;
            }

            server.middlewares.use('/__open-in-editor', (req, res, next) => {
                const requestUrl = new URL(req.url ?? '/', 'http://localhost');
                const fileParam = requestUrl.searchParams.get('file');
                if (!fileParam) {
                    res.statusCode = 400;
                    res.end('Missing file parameter');
                    return;
                }

                const normalized = fileParam.startsWith('file://') ? fileURLToPath(fileParam) : fileParam;
                const match = normalized.match(/:(\d+)(?::(\d+))?$/);
                const rawPath = normalized.replace(/:(\d+)(?::(\d+))?$/, '');
                const filePath = path.resolve(server.config.root, rawPath);

                if (!fs.existsSync(filePath)) {
                    next();
                    return;
                }

                const line = match?.[1];
                const column = match?.[2];
                const target = line ? (column ? `${filePath}:${line}:${column}` : `${filePath}:${line}`) : filePath;

                if (process.platform === 'win32') {
                    execFile(
                        'cmd.exe',
                        ['/c', 'antigravity-ide.cmd', '-r', '-g', target],
                        { windowsHide: true },
                        () => {},
                    );
                } else {
                    execFile('antigravity-ide', ['-r', '-g', target], () => {});
                }

                res.statusCode = 204;
                res.end();
            });
        },
    };
}

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        openInAntigravity(),
        vueDevTools({
            appendTo: 'resources/js/app.ts',
            launchEditor: preferredEditor,
        }),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
