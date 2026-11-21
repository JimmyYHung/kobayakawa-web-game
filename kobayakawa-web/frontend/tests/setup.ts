// Vitest setup file (referenced by vite.config.ts).
// Provides a fake localStorage so zustand `persist` middleware (used by
// authStore) does not crash in jsdom where localStorage is unavailable.
const localStorageMock = (() => {
  const store: Record<string, string> = {};
  return {
    getItem: (key: string) => (store[key] !== undefined ? store[key] : null),
    setItem: (key: string, value: string) => {
      store[key] = value;
    },
    removeItem: (key: string) => {
      delete store[key];
    },
    clear: () => {
      Object.keys(store).forEach((key) => delete store[key]);
    },
    // Expose the underlying store for assertions in tests.
    __store: store,
  };
})();

Object.defineProperty(window, 'localStorage', {
  value: localStorageMock,
  writable: true,
});
