import { defineConfig, createLogger } from 'vite';
import react from '@vitejs/plugin-react';

const logger = createLogger();
const origError = logger.error.bind(logger);
logger.error = (msg, opts) => {
  if (typeof msg === 'string' && msg.includes('ECONNRESET')) return;
  origError(msg, opts);
};

export default defineConfig({
  base: '/kobayakawa/',
  plugins: [react()],
  customLogger: logger,
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:3000',
        changeOrigin: true,
      },
      '/ws': {
        target: 'ws://localhost:3000',
        ws: true,
        logLevel: 'silent',
        configure: (proxy) => {
          proxy.on('error', (err) => {
            if (err && err.code === 'ECONNRESET') return;
            console.error('ws proxy error:', err);
          });
          proxy.on('proxyReqWs', (_proxyReq, _req, socket) => {
            socket.on('error', (err) => {
              if (err && err.code === 'ECONNRESET') return;
              console.error('ws proxy socket error:', err);
            });
          });
        },
      },
    },
  },
  build: {
    outDir: '../../static/kobayakawa',
    emptyOutDir: true,
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./tests/setup.ts'],
  },
});