import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import type { Mock } from 'vitest';
import { wsClient } from './client';

let createdInstance: MockWs | null = null;

class MockWs {
  static readonly CONNECTING = 0;
  static readonly OPEN = 1;
  static readonly CLOSING = 2;
  static readonly CLOSED = 3;

  url: string;
  readyState = MockWs.CONNECTING;
  onopen: ((evt: Event) => void) | null = null;
  onmessage: ((evt: MessageEvent) => void) | null = null;
  onclose: ((evt: CloseEvent) => void) | null = null;
  onerror: ((evt: Event) => void) | null = null;
  sent: string[] = [];
  closed = false;

  constructor(url: string) {
    this.url = url;
    createdInstance = this;
  }

  send(data: string) {
    this.sent.push(data);
  }

  close() {
    this.closed = true;
    this.readyState = MockWs.CLOSED;
    this.onclose?.(new CloseEvent('close', { code: 1000 }));
  }

  simulateOpen() {
    this.readyState = MockWs.OPEN;
    this.onopen?.(new Event('open'));
  }

  simulateMessage(data: string) {
    this.onmessage?.(new MessageEvent('message', { data }));
  }
}

let wsMock: Mock<[url: string], MockWs>;
const origWebSocket = window.WebSocket;
const origLocation = window.location;

beforeEach(() => {
  wsMock = vi.fn((url: string) => new MockWs(url));
  // 複製靜態屬性，避免 ws/client.ts 中 WebSocket.OPEN 為 undefined 導致連線判斷失誤
  (wsMock as unknown as Record<string, unknown>).CONNECTING = MockWs.CONNECTING;
  (wsMock as unknown as Record<string, unknown>).OPEN = MockWs.OPEN;
  (wsMock as unknown as Record<string, unknown>).CLOSING = MockWs.CLOSING;
  (wsMock as unknown as Record<string, unknown>).CLOSED = MockWs.CLOSED;
  window.WebSocket = wsMock as unknown as typeof WebSocket;

  Object.defineProperty(window, 'location', {
    value: { protocol: 'http:', host: 'localhost:5173' },
    writable: true,
    configurable: true,
  });

  createdInstance = null;
  wsClient.disconnect();
});

afterEach(() => {
  wsClient.disconnect();
  window.WebSocket = origWebSocket;
  Object.defineProperty(window, 'location', {
    value: origLocation,
    writable: true,
    configurable: true,
  });
  vi.restoreAllMocks();
});

describe('WebSocketClient connect / disconnect / isConnected', () => {
  it('should create WebSocket with correct URL', () => {
    wsClient.connect('room1', 'player1', 'token1');
    expect(wsMock).toHaveBeenCalledTimes(1);
    const url = wsMock.mock.calls[0][0] as string;
    expect(url).toContain('/ws/rooms/room1');
    expect(url).toContain('player_id=player1');
    expect(url).toContain('token=token1');
    expect(createdInstance).not.toBeNull();
    // 尚未 open
    expect(wsClient.isConnected()).toBe(false);
  });

  it('should report connected after simulated open', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();
    expect(wsClient.isConnected()).toBe(true);
  });

  it('should close connection on disconnect', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();
    wsClient.disconnect();
    expect(createdInstance!.closed).toBe(true);
    expect(wsClient.isConnected()).toBe(false);
  });

  it('connect when already open should be no-op', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();
    const first = createdInstance;
    wsClient.connect('room1', 'player1', 'token1');
    expect(wsMock).toHaveBeenCalledTimes(1);
    expect(createdInstance).toBe(first);
  });
});

describe('WebSocketClient send', () => {
  it('should queue message when not connected', () => {
    wsClient.connect('room1', 'player1', 'token1');
    wsClient.send({ type: 'ping' });
    expect(createdInstance!.sent).toEqual([]);
  });

  it('should send immediately when connected', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();
    wsClient.send({ type: 'ping' });
    expect(createdInstance!.sent.length).toBe(1);
    const payload = JSON.parse(createdInstance!.sent[0]);
    expect(payload.type).toBe('ping');
  });

  it('should flush queued messages after open', () => {
    wsClient.connect('room1', 'player1', 'token1');
    wsClient.send({ type: 'ping' });
    wsClient.send({ type: 'leave_room' });
    expect(createdInstance!.sent).toEqual([]);

    createdInstance!.simulateOpen();
    // flushMessageQueue 在 onopen 觸發時執行
    expect(createdInstance!.sent.length).toBe(2);
  });
});

describe('WebSocketClient listeners', () => {
  it('should notify registered listeners on message', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();

    const cb = vi.fn();
    wsClient.on('state_updated', cb);

    createdInstance!.simulateMessage(
      JSON.stringify({ type: 'state_updated', visible_state: { phase: 'action' } })
    );
    expect(cb).toHaveBeenCalledTimes(1);
    expect(cb.mock.calls[0][0].type).toBe('state_updated');
  });

  it('should notify wildcard listeners on any message', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();

    const cb = vi.fn();
    wsClient.onAny(cb);

    createdInstance!.simulateMessage(JSON.stringify({ type: 'pong' }));
    expect(cb).toHaveBeenCalledTimes(1);
  });

  it('should remove listener when unsubscribe called', () => {
    wsClient.connect('room1', 'player1', 'token1');
    createdInstance!.simulateOpen();

    const cb = vi.fn();
    const unsubscribe = wsClient.on('state_updated', cb);
    unsubscribe();

    createdInstance!.simulateMessage(
      JSON.stringify({ type: 'state_updated', visible_state: {} })
    );
    expect(cb).not.toHaveBeenCalled();
  });
});
