import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

const folder = (name: string) => fileURLToPath(new URL(name, import.meta.url));
const folders = ['app', 'assets', 'components', 'features', 'hooks', 'locales', 'pages', 'services'];

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: Object.fromEntries(folders.map((f) => [`@${f}`, folder(`./src/${f}`)])) },
  server: {
    host: '127.0.0.1',
    port: 4790,
    strictPort: true,
    // The program serves the API; in development the pages come from here.
    proxy: { '/api': { target: process.env.MOTION_STUDIO_API_URL ?? 'http://127.0.0.1:4789', changeOrigin: true, ws: true } },
  },
});
