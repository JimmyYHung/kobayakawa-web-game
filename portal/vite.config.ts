import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';

// Kobayakawa frontend lives outside the portal root. We serve its source
// through /kobayakawa/* on the same origin (5174) so the portal can host the
// game without a separate 5173 dev server.
const gameFrontendRoot = fileURLToPath(
  new URL('../kobayakawa-web/frontend', import.meta.url),
);
const portalRoot = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
  base: '/portal/',
  plugins: [
    react(),
    {
      name: 'kobayakawa-entry',
      configureServer(server) {
        // Always answer the game entry with the game's own index.html, so the
        // Vite HTML fallback (which only rewrites paths ending in .html) does
        // not substitute the portal's index.html.
        server.middlewares.use((req, res, next) => {
          if (req.url === '/kobayakawa' || req.url === '/kobayakawa/') {
            const entry = gameFrontendRoot + '/src/main.tsx';
            const html =
              '<!DOCTYPE html><html lang="zh-TW"><head><meta charset="UTF-8" />' +
              '<meta name="viewport" content="width=device-width, initial-scale=1.0" />' +
              '<title>小早川 (Kobayakawa)</title></head>' +
              '<body><div id="root"></div>' +
              `<script type="module" src="/@fs${entry}"></script>` +
              '</body></html>';
            server
              .transformIndexHtml(req.url, html, req.originalUrl)
              .then((out) => {
                res.statusCode = 200;
                res.setHeader('Content-Type', 'text/html');
                res.end(out);
              })
              .catch(next);
            return;
          }
          next();
        });
      },
    },
  ],
  server: {
    port: 5174,
    fs: {
      allow: [portalRoot, gameFrontendRoot],
    },
    proxy: {
      '/api': {
        target: 'http://localhost:3000',
        changeOrigin: true,
      },
      '/ws': {
        target: 'ws://localhost:3000',
        ws: true,
      },
    },
  },
  build: {
    outDir: '../static/portal',
    emptyOutDir: true,
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./tests/setup.ts'],
    globals: true,
  },
});