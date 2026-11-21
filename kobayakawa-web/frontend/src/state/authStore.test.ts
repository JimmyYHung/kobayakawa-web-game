import { describe, expect, it, beforeEach, afterEach } from 'vitest';
import { useAuthStore } from './authStore';

type MockPlayer = {
  id: string;
  name: string;
  seat: number;
  roomId: string;
  token: string;
};

const mockPlayer: MockPlayer = {
  id: 'p1',
  name: 'Alice',
  seat: 1,
  roomId: 'r1',
  token: 'abc123',
};

function getLocalStorage() {
  return window.localStorage as Storage & { __store: Record<string, string> };
}

function resetStore() {
  getLocalStorage().clear();
  useAuthStore.setState({
    player: null,
    playerId: null,
    roomId: null,
    token: null,
  });
}

beforeEach(() => {
  resetStore();
});

afterEach(() => {
  resetStore();
});

describe('authStore initial state', () => {
  it('should initialize with null values', () => {
    const state = useAuthStore.getState();
    expect(state.player).toBeNull();
    expect(state.playerId).toBeNull();
    expect(state.roomId).toBeNull();
    expect(state.token).toBeNull();
  });
});

describe('setAuth', () => {
  it('should set player, playerId, roomId and token', () => {
    const { setAuth } = useAuthStore.getState();
    setAuth(mockPlayer);

    const state = useAuthStore.getState();
    expect(state.player).toEqual(mockPlayer);
    expect(state.playerId).toBe('p1');
    expect(state.roomId).toBe('r1');
    expect(state.token).toBe('abc123');
  });

  it('should persist to localStorage', () => {
    const { setAuth } = useAuthStore.getState();
    setAuth(mockPlayer);

    const store = getLocalStorage().__store;
    const raw = store['kobayakawa-auth'];
    expect(raw).toBeDefined();
    const parsed = JSON.parse(raw!);
    const state = parsed.state;
    expect(state.player.name).toBe('Alice');
    expect(state.playerId).toBe('p1');
    expect(state.roomId).toBe('r1');
    expect(state.token).toBe('abc123');
  });
});

describe('clearAuth', () => {
  it('should clear all auth fields', () => {
    const { setAuth, clearAuth } = useAuthStore.getState();
    setAuth(mockPlayer);
    clearAuth();

    const state = useAuthStore.getState();
    expect(state.player).toBeNull();
    expect(state.playerId).toBeNull();
    expect(state.roomId).toBeNull();
    expect(state.token).toBeNull();
  });

  it('should persist null state after clearAuth', () => {
    const { setAuth, clearAuth } = useAuthStore.getState();
    setAuth(mockPlayer);
    clearAuth();

    const store = getLocalStorage().__store;
    const raw = store['kobayakawa-auth'];
    expect(raw).toBeDefined();
    const parsed = JSON.parse(raw!);
    const state = parsed.state;
    expect(state.player).toBeNull();
    expect(state.playerId).toBeNull();
    expect(state.roomId).toBeNull();
    expect(state.token).toBeNull();
  });
});

describe('updatePlayer', () => {
  it('should partially update existing player', () => {
    const { setAuth, updatePlayer } = useAuthStore.getState();
    setAuth(mockPlayer);
    updatePlayer({ name: 'Alice Updated' });

    const state = useAuthStore.getState();
    expect(state.player).toMatchObject({
      id: 'p1',
      name: 'Alice Updated',
      seat: 1,
      roomId: 'r1',
      token: 'abc123',
    });
    expect(state.playerId).toBe('p1');
    expect(state.roomId).toBe('r1');
    expect(state.token).toBe('abc123');
  });

  it('should be no-op when no player is set', () => {
    const { updatePlayer } = useAuthStore.getState();
    updatePlayer({ name: 'Nobody' });

    const state = useAuthStore.getState();
    expect(state.player).toBeNull();
  });
});

describe('persist partialize', () => {
  it('should only persist player, playerId, roomId, token', () => {
    const { setAuth } = useAuthStore.getState();
    setAuth(mockPlayer);

    const store = getLocalStorage().__store;
    const raw = store['kobayakawa-auth'];
    expect(raw).toBeDefined();
    const parsed = JSON.parse(raw!);
    expect(Object.keys(parsed.state).sort()).toEqual(
      ['player', 'playerId', 'roomId', 'token'].sort()
    );
  });
});
